use super::{
    data::{DataDivisionAsg, DataEntryId, DataEntryKind},
    environment::FileControlEntryAsg,
    procedure::ProcedureDivisionAsg,
};
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};

/// Independent ASG semantic auditor mirroring ProLeap's `AsgSemanticAuditor.java`.
///
/// Walks `DataDivisionAsg` and `ProcedureDivisionAsg` directly rather than
/// relying on IR-serialization counters.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AsgAuditSummary {
    pub total_asg_data_entries: usize,
    pub total_asg_level88_entries: usize,
    pub total_asg_paragraphs: usize,
    pub total_asg_statements: usize,
    pub total_asg_calls: usize,
    pub asg_variable_names: Vec<String>,
    pub asg_level88_names: Vec<String>,
    pub asg_paragraph_calls: Map<String, Value>,
}

impl AsgAuditSummary {
    /// Serialize to canonical IR `asgAuditSummary` JSON object.
    pub fn to_json(&self) -> Value {
        let mut audit = json!({
            "totalAsgDataEntries": self.total_asg_data_entries,
            "totalAsgLevel88Entries": self.total_asg_level88_entries,
            "totalAsgParagraphs": self.total_asg_paragraphs,
            "totalAsgStatements": self.total_asg_statements,
            "totalAsgCalls": self.total_asg_calls,
        });
        if !self.asg_variable_names.is_empty() {
            audit["asgVariableNames"] = json!(self.asg_variable_names);
        }
        if !self.asg_level88_names.is_empty() {
            audit["asgLevel88Names"] = json!(self.asg_level88_names);
        }
        if !self.asg_paragraph_calls.is_empty() {
            audit["asgParagraphCalls"] = Value::Object(self.asg_paragraph_calls.clone());
        }
        audit
    }
}

/// Audit a program unit's ASG divisions independently of the IR extractor.
pub fn audit_program_unit(
    data_asg: &DataDivisionAsg,
    proc_asg: &ProcedureDivisionAsg,
    file_controls: &[FileControlEntryAsg],
    known_data_names: &HashMap<String, String>,
    procedure_calls: usize,
    asg_paragraph_calls: Map<String, Value>,
) -> AsgAuditSummary {
    let mut summary = AsgAuditSummary {
        total_asg_paragraphs: proc_asg.paragraphs.len(),
        total_asg_statements: proc_asg
            .sections
            .iter()
            .map(|s| s.statements.len())
            .sum::<usize>()
            + proc_asg
                .paragraphs
                .iter()
                .map(|p| p.statements.len())
                .sum::<usize>(),
        total_asg_calls: procedure_calls,
        asg_paragraph_calls,
        ..Default::default()
    };

    let mut visited = HashSet::new();
    for fd in &data_asg.file_descriptions {
        for &id in &fd.roots {
            audit_data_entry_recursive(data_asg, id, &mut summary, &mut visited);
        }
    }
    for &id in &data_asg.working_storage_roots {
        audit_data_entry_recursive(data_asg, id, &mut summary, &mut visited);
    }
    for &id in &data_asg.linkage_roots {
        audit_data_entry_recursive(data_asg, id, &mut summary, &mut visited);
    }
    for &id in &data_asg.local_storage_roots {
        audit_data_entry_recursive(data_asg, id, &mut summary, &mut visited);
    }

    for fc in file_controls {
        for var in fc
            .file_status_var
            .iter()
            .chain(fc.record_key.iter())
            .chain(fc.relative_key.iter())
            .chain(fc.alternate_record_keys.iter())
        {
            if known_data_names.contains_key(&var.trim().to_ascii_uppercase()) {
                summary.total_asg_calls += 1;
            }
        }
    }

    summary
}

fn audit_data_entry_recursive(
    asg: &DataDivisionAsg,
    id: DataEntryId,
    summary: &mut AsgAuditSummary,
    visited: &mut HashSet<usize>,
) {
    if !visited.insert(id.0) {
        return;
    }
    let entry = &asg.entries[id.0];
    match &entry.kind {
        DataEntryKind::ExecSql(_) => {}
        DataEntryKind::Condition88(_) => {
            summary.total_asg_level88_entries += 1;
            if let Some(name) = &entry.name {
                let trimmed = name.trim();
                if !trimmed.is_empty() {
                    summary.asg_level88_names.push(trimmed.to_ascii_uppercase());
                }
            }
        }
        DataEntryKind::Group(g) => {
            summary.total_asg_data_entries += 1;
            if let Some(name) = &entry.name {
                let trimmed = name.trim();
                if !trimmed.is_empty() {
                    summary.asg_variable_names.push(trimmed.to_ascii_uppercase());
                }
            }
            if g.redefines.is_some() {
                summary.total_asg_calls += 1;
            }
            if let Some(occ) = &g.occurs {
                if occ.depending_on.is_some() {
                    summary.total_asg_calls += 1;
                }
            }
            for &child_id in &g.children {
                audit_data_entry_recursive(asg, child_id, summary, visited);
            }
        }
        DataEntryKind::Rename(r) => {
            summary.total_asg_data_entries += 1;
            if let Some(name) = &entry.name {
                let trimmed = name.trim();
                if !trimmed.is_empty() {
                    summary.asg_variable_names.push(trimmed.to_ascii_uppercase());
                }
            }
            if r.from.is_some() {
                summary.total_asg_calls += 1;
            }
            if r.thru.is_some() {
                summary.total_asg_calls += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::audit_program_unit;
    use crate::asg::{
        data::DataDivisionAsg, environment::EnvironmentDivisionAsg,
        procedure::ProcedureDivisionAsg,
    };
    use crate::cobol_runner::parse_cobol;
    use crate::preprocessor::{preprocess_str, PreprocessParams};
    use crate::SourceFormat;
    use serde_json::Map;
    use std::collections::HashMap;

    #[test]
    fn audits_data_and_procedure_asg_independently() {
        let cobol = r#"       IDENTIFICATION DIVISION.
       PROGRAM-ID. AUDTEST.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 WS-REC.
          05 WS-FLAG PIC X.
             88 WS-FLAG-ON VALUE 'Y'.
          05 WS-COUNT PIC 9(4).
       01 WS-ALIAS REDEFINES WS-REC PIC X(5).
       PROCEDURE DIVISION.
       MAIN-PARA.
           IF WS-FLAG-ON
               DISPLAY WS-COUNT
           END-IF
           GOBACK.
       HELPER-PARA.
           CONTINUE.
"#;
        let params = PreprocessParams {
            format: SourceFormat::Fixed,
            directories: &[],
            extensions: &[],
            ignore_syntax_errors: false,
            resolver: None,
        };
        let mut active = Vec::new();
        let (code, source_map) =
            preprocess_str(cobol, "AUDTEST.cbl", &params, &mut active).expect("preprocess_str");
        let tree = parse_cobol(&code, false).expect("parse_cobol");
        let env_asg = EnvironmentDivisionAsg::build_from_start(&tree, &code, &source_map);
        let data_asg = DataDivisionAsg::build_from_start(&tree, &code, &source_map);
        let proc_asg = ProcedureDivisionAsg::build_from_start(&tree, &code, &source_map);

        let summary = audit_program_unit(
            &data_asg,
            &proc_asg,
            &env_asg.file_controls,
            &HashMap::new(),
            0,
            Map::new(),
        );
        assert_eq!(summary.total_asg_data_entries, 4);
        assert_eq!(summary.total_asg_level88_entries, 1);
        assert_eq!(summary.total_asg_paragraphs, 2);
        assert_eq!(summary.total_asg_statements, 3);
        assert_eq!(summary.total_asg_calls, 1);
        assert_eq!(
            summary.asg_variable_names,
            vec!["WS-REC", "WS-FLAG", "WS-COUNT", "WS-ALIAS"]
        );
        assert_eq!(summary.asg_level88_names, vec!["WS-FLAG-ON"]);
    }
}
