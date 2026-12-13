#![forbid(unsafe_code)]

pub mod asg;
mod cobol_runner;
pub(crate) use cobol_grammar as grammar;
pub mod preprocessor;

pub use preprocessor::SourceFormat;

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
use std::path::{Path, PathBuf};

const PARSER_STACK_SIZE: usize = 16 * 1024 * 1024;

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
        };
        let prep = preprocessor::preprocess_file(&path, &params)?;
        let tree = cobol_runner::parse_cobol(&prep.code, options.ignore_syntax_errors)?;
        let fallback_name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("PROGRAM")
            .to_owned();
        let (program_id, _) = extract_id_division(&tree, &prep.code, &fallback_name);
        let environment =
            EnvironmentDivisionAsg::build_from_start(&tree, &prep.code, &prep.source_map);
        let data = DataDivisionAsg::build_from_start(&tree, &prep.code, &prep.source_map);
        let procedure =
            ProcedureDivisionAsg::build_from_start(&tree, &prep.code, &prep.source_map);
        Ok(ProgramAsg {
            program_id,
            source_map: prep.source_map,
            environment,
            data,
            procedure,
        })
    })
}

/// Configuration for parsing a COBOL source file with [`parse_file_with_config`].
#[derive(Clone, Debug)]
pub struct ParseOptions {
    pub format: SourceFormat,
    pub copybook_dirs: Vec<PathBuf>,
    pub copybook_extensions: Vec<String>,
    pub ignore_syntax_errors: bool,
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
    parse_file_with_options(
        path,
        &options.copybook_dirs,
        &options.copybook_extensions,
        options.format,
        options.ignore_syntax_errors,
    )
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
    };
    let prep = preprocessor::preprocess_file(path, &params)?;
    let tree = cobol_runner::parse_cobol(&prep.code, ignore_syntax_errors)?;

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

    let env_asg = EnvironmentDivisionAsg::build_from_start(&tree, &prep.code, &prep.source_map);
    let data_asg = DataDivisionAsg::build_from_start(&tree, &prep.code, &prep.source_map);
    let proc_asg = ProcedureDivisionAsg::build_from_start(&tree, &prep.code, &prep.source_map);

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

    let (program_id, id_metadata) = extract_id_division(&tree, &prep.code, &fallback_name);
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
