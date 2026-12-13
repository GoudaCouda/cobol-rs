pub mod document;
pub mod line_reader;
pub mod line_rewriter;
pub mod source_map;

pub use line_reader::SourceFormat;
pub use source_map::SourceMap;

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

/// A resolved copybook returned by a [`CopybookResolver`].
#[derive(Clone, Debug)]
pub struct ResolvedCopybook {
    /// Unique identifier used for cycle detection (e.g., canonical path or virtual path).
    pub key: PathBuf,
    /// Display file name recorded in the [`SourceMap`] (e.g., `"ACCOUNT.cpy"`).
    pub source_name: String,
    /// Raw COBOL source text of the copybook.
    pub content: String,
}

/// Pluggable copybook resolver for virtual filesystems, in-memory parsing, LSPs, or cloud storage.
pub trait CopybookResolver: Send + Sync {
    /// Resolve a `COPY` or `EXEC SQL INCLUDE` member name.
    ///
    /// Return `Ok(Some(copybook))` if found, `Ok(None)` if not found, or `Err(msg)` on error/ambiguity.
    fn resolve(&self, name: &str) -> Result<Option<ResolvedCopybook>, String>;
}

/// In-memory [`CopybookResolver`] backed by a case-insensitive map of member names to source text.
#[derive(Clone, Debug, Default)]
pub struct MemoryCopybookResolver {
    entries: HashMap<String, (String, String)>,
}

impl MemoryCopybookResolver {
    pub fn new() -> Self {
        Self::default()
    }

    /// Insert a copybook by member name (matched case-insensitively), display filename, and source text.
    pub fn insert(
        &mut self,
        name: impl Into<String>,
        source_name: impl Into<String>,
        content: impl Into<String>,
    ) -> &mut Self {
        let key = name.into().trim().to_ascii_uppercase();
        self.entries.insert(key, (source_name.into(), content.into()));
        self
    }
}

impl CopybookResolver for MemoryCopybookResolver {
    fn resolve(&self, name: &str) -> Result<Option<ResolvedCopybook>, String> {
        let key = name.trim().to_ascii_uppercase();
        let entry = self.entries.get(&key).or_else(|| {
            Path::new(&key)
                .file_stem()
                .and_then(|s| s.to_str())
                .and_then(|stem| self.entries.get(stem))
        });
        Ok(entry.map(|(source_name, content)| ResolvedCopybook {
            key: PathBuf::from(format!("memory://{source_name}")),
            source_name: source_name.clone(),
            content: content.clone(),
        }))
    }
}

pub struct PreprocessParams<'a> {
    pub format: SourceFormat,
    pub directories: &'a [PathBuf],
    pub extensions: &'a [String],
    pub ignore_syntax_errors: bool,
    pub resolver: Option<&'a dyn CopybookResolver>,
}

pub struct PreprocessResult {
    pub code: String,
    pub source_map: SourceMap,
}

pub fn preprocess_file(
    path: &Path,
    params: &PreprocessParams<'_>,
) -> Result<PreprocessResult, String> {
    let canonical = fs::canonicalize(path).map_err(|err| format!("{}: {err}", path.display()))?;
    let mut active = vec![canonical];
    let (code, source_map) = preprocess_file_with_active(path, params, &mut active)?;
    Ok(PreprocessResult { code, source_map })
}

pub(crate) fn preprocess_file_with_active(
    path: &Path,
    params: &PreprocessParams<'_>,
    active: &mut Vec<PathBuf>,
) -> Result<(String, SourceMap), String> {
    let content = fs::read_to_string(path).map_err(|err| format!("{}: {err}", path.display()))?;
    let source_name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_owned();
    preprocess_str(&content, &source_name, params, active)
}

pub fn preprocess_str(
    content: &str,
    source_file_name: &str,
    params: &PreprocessParams<'_>,
    active: &mut Vec<PathBuf>,
) -> Result<(String, SourceMap), String> {
    let lines = line_reader::read_lines(content, params.format)?;
    let serialized = line_rewriter::rewrite_and_serialize(lines);
    document::process_lines_with_source_map(
        &serialized.code,
        params,
        source_file_name,
        &serialized.line_map,
        active,
    )
}
