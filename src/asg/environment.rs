use super::{clean_context_text, SourceLocation};
use crate::{
    grammar::cobolparser::{
        AccessModeClauseContextAttrs, AlternateRecordKeyClauseContextAttrs,
        CompilationUnitContextAttrs, EnvironmentDivisionBodyContextAttrs,
        EnvironmentDivisionContextAttrs, FileControlClauseContextAttrs,
        FileControlEntryContextAttrs, FileControlParagraphContextAttrs,
        FileStatusClauseContextAttrs, InputOutputSectionContextAttrs,
        InputOutputSectionParagraphContextAttrs, OrganizationClauseContextAttrs,
        ProgramUnitContextAttrs, RecordKeyClauseContextAttrs, RelativeKeyClauseContextAttrs,
        SelectClauseContextAttrs, StartRuleContext, StartRuleContextAttrs,
    },
    preprocessor::SourceMap,
};
use antlr4rust::tree::ParseTree;
use serde_json::{json, Map, Value};

#[derive(Clone, Debug, Default)]
pub struct EnvironmentDivisionAsg {
    pub file_controls: Vec<FileControlEntryAsg>,
}

#[derive(Clone, Debug)]
pub struct FileControlEntryAsg {
    pub select_name: String,
    pub assign_to: Option<String>,
    pub organization: Option<String>,
    pub access_mode: Option<String>,
    pub file_status_var: Option<String>,
    pub record_key: Option<String>,
    pub relative_key: Option<String>,
    pub alternate_record_keys: Vec<String>,
    pub location: SourceLocation,
}

impl EnvironmentDivisionAsg {
    pub fn build_from_start<'input>(
        start: &StartRuleContext<'input>,
        code: &str,
        source_map: &SourceMap,
    ) -> Self {
        let mut asg = Self::default();
        let Some(cu) = start.compilationUnit() else {
            return asg;
        };
        let Some(pu) = cu.programUnit_all().into_iter().next() else {
            return asg;
        };
        let Some(env) = pu.environmentDivision() else {
            return asg;
        };
        for body in env.environmentDivisionBody_all() {
            let Some(io) = body.inputOutputSection() else {
                continue;
            };
            for para in io.inputOutputSectionParagraph_all() {
                let Some(fc_para) = para.fileControlParagraph() else {
                    continue;
                };
                for entry_ctx in fc_para.fileControlEntry_all() {
                    let select_name = entry_ctx
                        .selectClause()
                        .and_then(|s| s.fileName())
                        .map(|f| f.get_text())
                        .unwrap_or_default();
                    let location = SourceLocation::from_ctx(&*entry_ctx, source_map);
                    let mut entry = FileControlEntryAsg {
                        select_name,
                        assign_to: None,
                        organization: None,
                        access_mode: None,
                        file_status_var: None,
                        record_key: None,
                        relative_key: None,
                        alternate_record_keys: Vec::new(),
                        location,
                    };
                    for clause in entry_ctx.fileControlClause_all() {
                        if let Some(assign) = clause.assignClause() {
                            let raw = clean_context_text(&*assign, code);
                            entry.assign_to = Some(clean_assign_to(&raw));
                        } else if let Some(org) = clause.organizationClause() {
                            entry.organization = extract_organization(&org, code);
                        } else if let Some(acc) = clause.accessModeClause() {
                            entry.access_mode = extract_access_mode(&acc, code);
                        } else if let Some(fs) = clause.fileStatusClause() {
                            let val = fs
                                .qualifiedDataName_all()
                                .into_iter()
                                .next()
                                .map(|q| q.get_text())
                                .unwrap_or_else(|| clean_file_status(&clean_context_text(&*fs, code)));
                            entry.file_status_var = Some(val);
                        } else if let Some(rk) = clause.recordKeyClause() {
                            let val = rk
                                .qualifiedDataName()
                                .map(|q| q.get_text())
                                .unwrap_or_else(|| clean_record_key(&clean_context_text(&*rk, code)));
                            entry.record_key = Some(val);
                        } else if let Some(rel) = clause.relativeKeyClause() {
                            if let Some(q) = rel.qualifiedDataName() {
                                entry.relative_key = Some(q.get_text());
                            }
                        } else if let Some(ark) = clause.alternateRecordKeyClause() {
                            if let Some(q) = ark.qualifiedDataName() {
                                entry.alternate_record_keys.push(q.get_text());
                            }
                        }
                    }
                    asg.file_controls.push(entry);
                }
            }
        }
        asg
    }
}

impl FileControlEntryAsg {
    pub fn to_json(&self) -> Value {
        let mut map = Map::new();
        map.insert("selectName".into(), json!(self.select_name));
        if let Some(v) = &self.assign_to {
            map.insert("assignTo".into(), json!(v));
        }
        if let Some(v) = &self.organization {
            map.insert("organization".into(), json!(v));
        }
        if let Some(v) = &self.access_mode {
            map.insert("accessMode".into(), json!(v));
        }
        if let Some(v) = &self.file_status_var {
            map.insert("fileStatusVar".into(), json!(v));
        }
        if let Some(v) = &self.record_key {
            map.insert("recordKey".into(), json!(v));
        }
        if !self.alternate_record_keys.is_empty() {
            map.insert("alternateRecordKeys".into(), json!(self.alternate_record_keys));
        }
        map.insert("location".into(), self.location.to_json());
        Value::Object(map)
    }
}

fn clean_assign_to(raw: &str) -> String {
    let mut s = raw.trim();
    if s.len() >= 6 && s[..6].eq_ignore_ascii_case("ASSIGN") {
        s = s[6..].trim_start();
    }
    if s.len() >= 2 && s[..2].eq_ignore_ascii_case("TO") && (s.len() == 2 || s.as_bytes()[2].is_ascii_whitespace()) {
        s = s[2..].trim_start();
    }
    s = s.trim();
    s.trim_matches(|c| c == '\'' || c == '"').trim().to_owned()
}

fn extract_organization<'input>(
    ctx: &crate::grammar::cobolparser::OrganizationClauseContext<'input>,
    code: &str,
) -> Option<String> {
    if ctx.LINE().is_some() && ctx.SEQUENTIAL().is_some() {
        return Some("LINE_SEQUENTIAL".to_owned());
    }
    if ctx.SEQUENTIAL().is_some() {
        return Some("SEQUENTIAL".to_owned());
    }
    if ctx.RELATIVE().is_some() {
        return Some("RELATIVE".to_owned());
    }
    if ctx.INDEXED().is_some() {
        return Some("INDEXED".to_owned());
    }
    let raw = clean_context_text(ctx, code);
    Some(raw)
}

fn extract_access_mode<'input>(
    ctx: &crate::grammar::cobolparser::AccessModeClauseContext<'input>,
    code: &str,
) -> Option<String> {
    if ctx.SEQUENTIAL().is_some() {
        return Some("SEQUENTIAL".to_owned());
    }
    if ctx.RANDOM().is_some() {
        return Some("RANDOM".to_owned());
    }
    if ctx.DYNAMIC().is_some() {
        return Some("DYNAMIC".to_owned());
    }
    if ctx.EXCLUSIVE().is_some() {
        return Some("EXCLUSIVE".to_owned());
    }
    Some(clean_context_text(ctx, code))
}

fn clean_file_status(raw: &str) -> String {
    let mut s = raw.trim();
    for kw in ["FILE", "STATUS", "IS"] {
        if s.len() >= kw.len()
            && s[..kw.len()].eq_ignore_ascii_case(kw)
            && (s.len() == kw.len() || s.as_bytes()[kw.len()].is_ascii_whitespace())
        {
            s = s[kw.len()..].trim_start();
        }
    }
    s.trim().to_owned()
}

fn clean_record_key(raw: &str) -> String {
    let mut s = raw.trim();
    for kw in ["RECORD", "KEY", "IS"] {
        if s.len() >= kw.len()
            && s[..kw.len()].eq_ignore_ascii_case(kw)
            && (s.len() == kw.len() || s.as_bytes()[kw.len()].is_ascii_whitespace())
        {
            s = s[kw.len()..].trim_start();
        }
    }
    s.trim().to_owned()
}
