pub mod document;
pub mod line_reader;
pub mod line_rewriter;
pub mod source_map;

pub use line_reader::SourceFormat;
pub use source_map::SourceMap;

use std::{
    fs,
    path::{Path, PathBuf},
};

pub struct PreprocessParams<'a> {
    pub format: SourceFormat,
    pub directories: &'a [PathBuf],
    pub extensions: &'a [String],
    pub ignore_syntax_errors: bool,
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
