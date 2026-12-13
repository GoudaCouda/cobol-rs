#![forbid(unsafe_code)]

pub mod asg;
mod cobol_runner;
pub(crate) use cobol_grammar as grammar;
pub mod preprocessor;
#[cfg(all(target_arch = "wasm32", feature = "wasm"))]
pub mod wasm;

pub use asg::visitor::{walk_program, AsgVisitor};
pub use preprocessor::{
    CopybookResolver, MemoryCopybookResolver, ResolvedCopybook, SourceFormat,
};

use asg::{
    auditor::audit_program_unit,
    data::DataDivisionAsg,
    data_extractor::{extract_data_division, DataFieldIr, ExtractedDataDivision},
    environment::{EnvironmentDivisionAsg, FileControlEntryAsg},
    procedure::ProcedureDivisionAsg,
    procedure_extractor::extract_procedure_division,
};
use grammar::cobolparser::{
    CompilationUnitContextAttrs, IdentificationDivisionBodyContextAttrs,
    IdentificationDivisionContextAttrs, ProgramIdParagraphContextAttrs, ProgramUnitContextAttrs,
    StartRuleContext, StartRuleContextAttrs,
};
use preprocessor::{PreprocessParams, SourceMap};
use serde_json::{json, Value};
use std::{
    fmt,
    path::{Path, PathBuf},
    sync::Arc,
};

#[cfg(not(target_arch = "wasm32"))]
const PARSER_STACK_SIZE: usize = 16 * 1024 * 1024;

#[cfg(not(target_arch = "wasm32"))]
fn run_with_parser_stack<T, F>(f: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, String> + Send + 'static,
{
    std::thread::Builder::new()
        .stack_size(PARSER_STACK_SIZE)
        .spawn(f)
        .map_err(|e| e.to_string())?
        .join()
        .map_err(|_| "parser thread panicked".to_owned())?
}

#[cfg(target_arch = "wasm32")]
fn run_with_parser_stack<T, F>(f: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, String> + Send + 'static,
{
    f()
}

/// Lowered Abstract Semantic Graph (ASG) for a COBOL program unit.
#[derive(Clone, Debug)]
pub struct ProgramAsg {
    pub program_id: String,
    pub source_map: SourceMap,
    pub environment: EnvironmentDivisionAsg,
    pub data: DataDivisionAsg,
    pub procedure: ProcedureDivisionAsg,
}

/// Analyze a COBOL source file and return its typed Abstract Semantic Graph ([`ProgramAsg`]).
///
/// # Errors
///
/// Returns a diagnostic on source I/O errors, missing or ambiguous copybooks,
/// or invalid syntax (when `ignore_syntax_errors` is `false`).
///
/// ```no_run
/// use cobol_rs::{analyze_file, ParseOptions};
/// use std::path::{Path, PathBuf};
///
/// let options = ParseOptions {
///     copybook_dirs: vec![PathBuf::from("./copybooks")],
///     ..ParseOptions::default()
/// };
/// let program = analyze_file(Path::new("HELLO.cbl"), &options)?;
/// println!("Program: {}", program.program_id);
/// for para in &program.procedure.paragraphs {
///     println!("  Paragraph: {} ({} statements)", para.name, para.statements.len());
/// }
/// # Ok::<(), String>(())
/// ```
pub fn analyze_file(path: &Path, options: &ParseOptions) -> Result<ProgramAsg, String> {
    let path = path.to_path_buf();
    let options = options.clone();
    run_with_parser_stack(move || {
        let params = PreprocessParams {
            format: options.format,
            directories: &options.copybook_dirs,
            extensions: &options.copybook_extensions,
            ignore_syntax_errors: options.ignore_syntax_errors,
            resolver: options.copybook_resolver.as_deref(),
        };
        let prep = preprocessor::preprocess_file(&path, &params)?;
        build_program_asg(&prep.code, prep.source_map, &path, options.ignore_syntax_errors)
    })
}

/// Analyze in-memory COBOL source text and return its typed Abstract Semantic Graph ([`ProgramAsg`]).
///
/// Use [`ParseOptions::copybook_resolver`] (e.g. [`MemoryCopybookResolver`]) or
/// [`ParseOptions::copybook_dirs`] to resolve `COPY` and `EXEC SQL INCLUDE` directives.
///
/// # Errors
///
/// Returns a diagnostic on missing/cyclic copybooks or invalid syntax.
///
/// ```
/// use cobol_rs::{analyze_str, walk_program, AsgVisitor, ParseOptions};
/// use cobol_rs::asg::procedure::ParagraphAsg;
///
/// let src = "       IDENTIFICATION DIVISION.\n\
///            \x20      PROGRAM-ID. DEMO.\n\
///            \x20      PROCEDURE DIVISION.\n\
///            \x20      MAIN-PARA.\n\
///            \x20          STOP RUN.\n";
/// let program = analyze_str(src, "DEMO.cbl", &ParseOptions::default())?;
/// assert_eq!(program.program_id, "DEMO");
/// # Ok::<(), String>(())
/// ```
pub fn analyze_str(
    content: &str,
    source_name: &str,
    options: &ParseOptions,
) -> Result<ProgramAsg, String> {
    let content = content.to_owned();
    let source_name = source_name.to_owned();
    let options = options.clone();
    run_with_parser_stack(move || {
        let params = PreprocessParams {
            format: options.format,
            directories: &options.copybook_dirs,
            extensions: &options.copybook_extensions,
            ignore_syntax_errors: options.ignore_syntax_errors,
            resolver: options.copybook_resolver.as_deref(),
        };
        let mut active = vec![PathBuf::from(format!("memory://{source_name}"))];
        let (code, source_map) =
            preprocessor::preprocess_str(&content, &source_name, &params, &mut active)?;
        build_program_asg(
            &code,
            source_map,
            Path::new(&source_name),
            options.ignore_syntax_errors,
        )
    })
}

fn build_program_asg(
    code: &str,
    source_map: SourceMap,
    path: &Path,
    ignore_syntax_errors: bool,
) -> Result<ProgramAsg, String> {
    let tree = cobol_runner::parse_cobol(code, ignore_syntax_errors)?;
    let fallback_name = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("PROGRAM")
        .to_owned();
    let (program_id, _) = extract_id_division(&tree, code, &fallback_name);
    let environment = EnvironmentDivisionAsg::build_from_start(&tree, code, &source_map);
    let data = DataDivisionAsg::build_from_start(&tree, code, &source_map);
    let procedure = ProcedureDivisionAsg::build_from_start(&tree, code, &source_map);
    Ok(ProgramAsg {
        program_id,
        source_map,
        environment,
        data,
        procedure,
    })
}

/// Configuration for parsing or analyzing COBOL source with [`parse_file_with_config`],
/// [`parse_str`], [`analyze_file`], or [`analyze_str`].
#[derive(Clone)]
pub struct ParseOptions {
    pub format: SourceFormat,
    pub copybook_dirs: Vec<PathBuf>,
    pub copybook_extensions: Vec<String>,
    pub ignore_syntax_errors: bool,
    pub copybook_resolver: Option<Arc<dyn CopybookResolver>>,
}

impl fmt::Debug for ParseOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ParseOptions")
            .field("format", &self.format)
            .field("copybook_dirs", &self.copybook_dirs)
            .field("copybook_extensions", &self.copybook_extensions)
            .field("ignore_syntax_errors", &self.ignore_syntax_errors)
            .field("has_copybook_resolver", &self.copybook_resolver.is_some())
            .finish()
    }
}

impl Default for ParseOptions {
    fn default() -> Self {
        Self {
            format: SourceFormat::Fixed,
            copybook_dirs: Vec::new(),
            copybook_extensions: vec![
                "cpy".to_owned(),
                "cbl".to_owned(),
                "cob".to_owned(),
                "copy".to_owned(),
                "inc".to_owned(),
                "txt".to_owned(),
                String::new(),
            ],
            ignore_syntax_errors: false,
            copybook_resolver: None,
        }
    }
}

/// Parse a COBOL source file into canonical IR v3 using [`ParseOptions`].
///
/// # Errors
///
/// Returns a diagnostic on source I/O errors, missing or ambiguous copybooks,
/// invalid syntax, or a construct outside the supported slice.
///
/// ```no_run
/// use cobol_rs::{parse_file_with_config, ParseOptions, SourceFormat};
/// use std::path::Path;
///
/// let options = ParseOptions {
///     format: SourceFormat::Fixed,
///     ..ParseOptions::default()
/// };
/// let ir = parse_file_with_config(Path::new("HELLO.cbl"), &options)?;
/// assert_eq!(ir["irSchemaVersion"], 3);
/// # Ok::<(), String>(())
/// ```
pub fn parse_file_with_config(path: &Path, options: &ParseOptions) -> Result<Value, String> {
    let path = path.to_path_buf();
    let options = options.clone();
    run_with_parser_stack(move || {
        let params = PreprocessParams {
            format: options.format,
            directories: &options.copybook_dirs,
            extensions: &options.copybook_extensions,
            ignore_syntax_errors: options.ignore_syntax_errors,
            resolver: options.copybook_resolver.as_deref(),
        };
        let prep = preprocessor::preprocess_file(&path, &params)?;
        build_ir_from_preprocessed(&prep.code, &prep.source_map, &path, options.format, options.ignore_syntax_errors)
    })
}

/// Parse in-memory COBOL source text into canonical IR v3 JSON using a JSON map of copybooks.
///
/// `copybooks_json` is a JSON object mapping copybook paths or names to their source text
/// (an empty or whitespace-only string is treated as `{}`).
///
/// # Errors
///
/// Returns a diagnostic if `format` is invalid, `copybooks_json` is malformed,
/// copybook resolution fails or cycles, or parsing fails.
pub fn parse_source_with_copybooks_json(
    source: &str,
    source_name: &str,
    copybooks_json: &str,
    format: &str,
    ignore_syntax_errors: bool,
) -> Result<String, String> {
    let source_format = SourceFormat::from_arg(format)
        .map_err(|_| format!("invalid source format '{format}'"))?;

    let copybooks: std::collections::HashMap<String, String> = if copybooks_json.trim().is_empty() {
        std::collections::HashMap::new()
    } else {
        serde_json::from_str(copybooks_json)
            .map_err(|e| format!("invalid copybooks JSON: {e}"))?
    };

    let mut entries: Vec<(String, String)> = copybooks.into_iter().collect();
    entries.sort_by(|a, b| a.0.cmp(&b.0));

    let mut resolver = MemoryCopybookResolver::new();
    let mut registered = std::collections::HashSet::new();

    for (key, content) in &entries {
        let upper = key.trim().to_ascii_uppercase();
        if registered.insert(upper) {
            resolver.insert(key, key, content);
        }
    }
    for (key, content) in &entries {
        let basename = key.rsplit(['/', '\\']).next().unwrap_or(key).trim();
        let upper_base = basename.to_ascii_uppercase();
        if !upper_base.is_empty() && registered.insert(upper_base) {
            resolver.insert(basename, key, content);
        }
    }
    for (key, content) in &entries {
        let basename = key.rsplit(['/', '\\']).next().unwrap_or(key).trim();
        let stem = basename
            .rsplit_once('.')
            .map(|(s, _)| s)
            .unwrap_or(basename);
        let upper_stem = stem.to_ascii_uppercase();
        if !upper_stem.is_empty() && registered.insert(upper_stem) {
            resolver.insert(stem, key, content);
        }
    }

    let options = ParseOptions {
        format: source_format,
        ignore_syntax_errors,
        copybook_resolver: Some(Arc::new(resolver)),
        ..ParseOptions::default()
    };

    let ir = parse_str(source, source_name, &options)?;
    serde_json::to_string(&ir).map_err(|e| format!("failed to serialize IR v3: {e}"))
}

/// Parse in-memory COBOL source text into canonical IR v3 using [`ParseOptions`].
///
/// # Errors
///
/// Returns a diagnostic on missing/cyclic copybooks or invalid syntax.
pub fn parse_str(
    content: &str,
    source_name: &str,
    options: &ParseOptions,
) -> Result<Value, String> {
    let content = content.to_owned();
    let source_name = source_name.to_owned();
    let options = options.clone();
    run_with_parser_stack(move || {
        let params = PreprocessParams {
            format: options.format,
            directories: &options.copybook_dirs,
            extensions: &options.copybook_extensions,
            ignore_syntax_errors: options.ignore_syntax_errors,
            resolver: options.copybook_resolver.as_deref(),
        };
        let mut active = vec![PathBuf::from(format!("memory://{source_name}"))];
        let (code, source_map) =
            preprocessor::preprocess_str(&content, &source_name, &params, &mut active)?;
        build_ir_from_preprocessed(
            &code,
            &source_map,
            Path::new(&source_name),
            options.format,
            options.ignore_syntax_errors,
        )
    })
}

/// Parse a COBOL source file into canonical IR v3 using FIXED format and strict syntax checking.
///
/// # Errors
///
/// Returns a diagnostic on source I/O errors, missing or ambiguous copybooks,
/// invalid syntax, or a construct outside the supported slice.
///
/// ```no_run
/// use std::path::Path;
/// let ir = cobol_rs::parse_file(Path::new("HELLO.cbl"), &[], &[])?;
/// assert_eq!(ir["irSchemaVersion"], 3);
/// # Ok::<(), String>(())
/// ```
pub fn parse_file(
    path: &Path,
    directories: &[PathBuf],
    extensions: &[String],
) -> Result<Value, String> {
    parse_file_with_options(path, directories, extensions, SourceFormat::Fixed, false)
}

/// Parse a COBOL source file into canonical IR v3 with explicit format and syntax options.
///
/// # Errors
///
/// Returns a diagnostic on source I/O errors, missing or ambiguous copybooks,
/// invalid syntax, or a construct outside the supported slice.
pub fn parse_file_with_options(
    path: &Path,
    directories: &[PathBuf],
    extensions: &[String],
    format: SourceFormat,
    ignore_syntax_errors: bool,
) -> Result<Value, String> {
    let path = path.to_path_buf();
    let directories = directories.to_vec();
    let extensions = extensions.to_vec();
    run_with_parser_stack(move || {
        parse_file_inner(&path, &directories, &extensions, format, ignore_syntax_errors)
    })
}

fn parse_file_inner(
    path: &Path,
    directories: &[PathBuf],
    extensions: &[String],
    format: SourceFormat,
    ignore_syntax_errors: bool,
) -> Result<Value, String> {
    let params = PreprocessParams {
        format,
        directories,
        extensions,
        ignore_syntax_errors,
        resolver: None,
    };
    let prep = preprocessor::preprocess_file(path, &params)?;
    build_ir_from_preprocessed(&prep.code, &prep.source_map, path, format, ignore_syntax_errors)
}

fn build_ir_from_preprocessed(
    code: &str,
    source_map: &SourceMap,
    path: &Path,
    format: SourceFormat,
    ignore_syntax_errors: bool,
) -> Result<Value, String> {
    let tree = cobol_runner::parse_cobol(code, ignore_syntax_errors)?;

    let primary_file = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_owned();
    let fallback_name = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("PROGRAM")
        .to_owned();

    let env_asg = EnvironmentDivisionAsg::build_from_start(&tree, code, source_map);
    let data_asg = DataDivisionAsg::build_from_start(&tree, code, source_map);
    let proc_asg = ProcedureDivisionAsg::build_from_start(&tree, code, source_map);

    let extracted_data = extract_data_division(&data_asg, &primary_file);
    if extracted_data.working_storage_bytes > i32::MAX as i64 {
        return Err("working storage exceeds size limit".to_owned());
    }

    let extracted_proc = extract_procedure_division(&proc_asg, &extracted_data);
    let controls_json: Vec<Value> = env_asg
        .file_controls
        .iter()
        .map(FileControlEntryAsg::to_json)
        .collect();
    let dictionary = build_dictionary_json(&extracted_data, &env_asg.file_controls, &controls_json);

    let audit_summary = audit_program_unit(
        &data_asg,
        &proc_asg,
        &env_asg.file_controls,
        &extracted_data.name_to_id,
        extracted_proc.total_asg_calls,
        extracted_proc.asg_paragraph_calls,
    );
    let audit = audit_summary.to_json();

    let (program_id, id_metadata) = extract_id_division(&tree, code, &fallback_name);
    let mut ir = json!({
        "irSchemaVersion": 3,
        "format": format.as_str(),
        "programId": program_id,
        "dataDictionary": dictionary,
        "asgAuditSummary": audit,
    });
    for (key, value) in id_metadata {
        ir[key] = json!(value);
    }
    if !extracted_proc.sections.is_empty() {
        ir["sections"] = json!(extracted_proc.sections);
    }
    if !extracted_proc.paragraphs.is_empty() {
        ir["paragraphs"] = json!(extracted_proc.paragraphs);
    }
    if !extracted_proc.using_parameters.is_empty() {
        ir["usingParameters"] = json!(extracted_proc.using_parameters);
    }
    if let Some(gp) = extracted_proc.giving_parameter {
        ir["givingParameter"] = json!(gp);
    }
    if let Some(gfid) = extracted_proc.giving_field_id {
        ir["givingFieldId"] = json!(gfid);
    }
    Ok(ir)
}

fn extract_id_division<'input>(
    start: &StartRuleContext<'input>,
    code: &str,
    fallback_name: &str,
) -> (String, Vec<(&'static str, String)>) {
    let mut program_id = fallback_name.to_owned();
    let mut out = Vec::new();
    let Some(cu) = start.compilationUnit() else {
        return (program_id, out);
    };
    let Some(pu) = cu.programUnit_all().into_iter().next() else {
        return (program_id, out);
    };
    let Some(id_div) = pu.identificationDivision() else {
        return (program_id, out);
    };
    if let Some(pid) = id_div.programIdParagraph() {
        if let Some(pname) = pid.programName() {
            let text = asg::clean_context_text(&*pname, code);
            let cleaned = text.trim_matches(|c| c == '\'' || c == '"').trim();
            if !cleaned.is_empty() {
                program_id = cleaned.to_owned();
            }
        }
    }
    for body in id_div.identificationDivisionBody_all() {
        if let Some(p) = body.authorParagraph() {
            let raw = asg::clean_context_text(&*p, code);
            out.push(("author", strip_id_prefix(&raw, "AUTHOR")));
        }
        if let Some(p) = body.installationParagraph() {
            let raw = asg::clean_context_text(&*p, code);
            out.push(("installation", strip_id_prefix(&raw, "INSTALLATION")));
        }
        if let Some(p) = body.dateWrittenParagraph() {
            let raw = asg::clean_context_text(&*p, code);
            out.push(("dateWritten", strip_id_prefix(&raw, "DATE-WRITTEN")));
        }
        if let Some(p) = body.dateCompiledParagraph() {
            let raw = asg::clean_context_text(&*p, code);
            out.push(("dateCompiled", strip_id_prefix(&raw, "DATE-COMPILED")));
        }
    }
    (program_id, out)
}

fn strip_id_prefix(raw: &str, keyword: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.len() >= keyword.len() && trimmed[..keyword.len()].eq_ignore_ascii_case(keyword) {
        let rest = &trimmed[keyword.len()..];
        let rest = rest.strip_prefix('.').unwrap_or(rest);
        return rest.trim().to_owned();
    }
    trimmed.to_owned()
}

fn build_dictionary_json(
    extracted: &ExtractedDataDivision,
    file_controls: &[FileControlEntryAsg],
    controls_json: &[Value],
) -> Value {
    let mut dictionary = json!({});
    dictionary["workingStorageBytes"] = json!(extracted.working_storage_bytes);

    if !extracted.file_section.is_empty() {
        let fds: Vec<Value> = extracted
            .file_section
            .iter()
            .map(|(name, loc, records)| {
                let mut fd_obj = json!({
                    "name": name,
                    "location": loc.to_json(),
                });
                if let Some(fc) = file_controls
                    .iter()
                    .find(|c| c.select_name.eq_ignore_ascii_case(name))
                {
                    fd_obj["selectName"] = json!(fc.select_name);
                    if let Some(assign) = &fc.assign_to {
                        fd_obj["assignTo"] = json!(assign);
                    }
                }
                if !records.is_empty() {
                    fd_obj["records"] =
                        Value::Array(records.iter().map(DataFieldIr::to_json).collect());
                }
                fd_obj
            })
            .collect();
        dictionary["fileSection"] = Value::Array(fds);
    }

    if !extracted.working_storage.is_empty() {
        dictionary["workingStorageSection"] = Value::Array(
            extracted
                .working_storage
                .iter()
                .map(DataFieldIr::to_json)
                .collect(),
        );
    }
    if !extracted.linkage.is_empty() {
        dictionary["linkageSection"] =
            Value::Array(extracted.linkage.iter().map(DataFieldIr::to_json).collect());
    }
    if !extracted.local_storage.is_empty() {
        dictionary["localStorageSection"] = Value::Array(
            extracted
                .local_storage
                .iter()
                .map(DataFieldIr::to_json)
                .collect(),
        );
    }
    if !controls_json.is_empty() {
        dictionary["fileControls"] = json!(controls_json);
    }
    if !extracted.sql_declarations.is_empty() {
        let blocks: Vec<Value> = extracted
            .sql_declarations
            .iter()
            .map(|b| {
                json!({
                    "rawSql": b.raw_sql,
                    "section": b.section,
                    "location": b.location.to_json(),
                })
            })
            .collect();
        dictionary["sqlDeclarations"] = Value::Array(blocks);
    }
    dictionary
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_in_memory_source_with_virtual_copybook_resolver() {
        let mut resolver = MemoryCopybookResolver::new();
        resolver.insert(
            "ACCTCOPY",
            "ACCTCOPY.cpy",
            "       01 WS-ACCT-ID PIC X(8).\n",
        );
        let options = ParseOptions {
            copybook_resolver: Some(Arc::new(resolver)),
            ..ParseOptions::default()
        };
        let src = r#"       IDENTIFICATION DIVISION.
       PROGRAM-ID. MEMTEST.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           COPY ACCTCOPY REPLACING ==WS-ACCT-ID== BY ==WS-CUST-ID==.
       PROCEDURE DIVISION.
       MAIN-PARA.
           MOVE '12345678' TO WS-CUST-ID.
           STOP RUN.
"#;
        let ir = parse_str(src, "MEMTEST.cbl", &options).expect("parse_str");
        assert_eq!(ir["programId"], "MEMTEST");
        let ws = ir["dataDictionary"]["workingStorageSection"]
            .as_array()
            .expect("workingStorageSection");
        assert_eq!(ws.len(), 1);
        assert_eq!(ws[0]["name"], "WS-CUST-ID");
        assert_eq!(ws[0]["location"]["sourceFile"], "ACCTCOPY.cpy");
    }

    #[test]
    fn rejects_cyclic_in_memory_copybooks() {
        let mut resolver = MemoryCopybookResolver::new();
        resolver.insert("LOOPA", "LOOPA.cpy", "           COPY LOOPB.\n");
        resolver.insert("LOOPB", "LOOPB.cpy", "           COPY LOOPA.\n");
        let options = ParseOptions {
            copybook_resolver: Some(Arc::new(resolver)),
            ..ParseOptions::default()
        };
        let src = r#"       IDENTIFICATION DIVISION.
       PROGRAM-ID. CYCLIC.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           COPY LOOPA.
       PROCEDURE DIVISION.
       MAIN-PARA.
           STOP RUN.
"#;
        let err = parse_str(src, "CYCLIC.cbl", &options).expect_err("expected cycle error");
        assert!(err.contains("cyclic COPY"), "unexpected error: {err}");
    }

    #[test]
    fn nested_in_memory_copybooks_resolve_without_fs_dirs() {
        let mut resolver = MemoryCopybookResolver::new();
        resolver.insert(
            "OUTER",
            "copy/OUTER.cpy",
            "       01 WS-OUTER.\n           COPY INNER.\n",
        );
        resolver.insert("INNER", "copy/INNER.cpy", "           05 WS-INNER PIC X(4).\n");
        let options = ParseOptions {
            copybook_dirs: vec![],
            copybook_resolver: Some(Arc::new(resolver)),
            ..ParseOptions::default()
        };
        let src = r#"       IDENTIFICATION DIVISION.
       PROGRAM-ID. NESTED.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           COPY OUTER.
       PROCEDURE DIVISION.
       MAIN-PARA.
           MOVE 'ABCD' TO WS-INNER.
           STOP RUN.
"#;
        let ir = parse_str(src, "NESTED.cbl", &options).expect("parse_str");
        assert_eq!(ir["programId"], "NESTED");
        let ws = ir["dataDictionary"]["workingStorageSection"]
            .as_array()
            .expect("workingStorageSection");
        assert_eq!(ws.len(), 1);
        assert_eq!(ws[0]["name"], "WS-OUTER");
        assert_eq!(ws[0]["location"]["sourceFile"], "copy/OUTER.cpy");
        let children = ws[0]["children"].as_array().expect("children");
        assert_eq!(children.len(), 1);
        assert_eq!(children[0]["name"], "WS-INNER");
        assert_eq!(children[0]["location"]["sourceFile"], "copy/INNER.cpy");
    }
}
