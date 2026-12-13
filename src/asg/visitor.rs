use super::{
    data::{DataDivisionAsg, DataEntry, DataEntryId, DataEntryKind, FileDescriptionAsg},
    environment::{EnvironmentDivisionAsg, FileControlEntryAsg},
    procedure::{ParagraphAsg, ProcedureDivisionAsg, SectionAsg},
    statement_asg::StatementAsg,
};
use crate::ProgramAsg;

/// Visitor trait for exhaustively traversing a lowered COBOL [`ProgramAsg`].
///
/// Implement only the callbacks you care about and drive traversal with
/// [`walk_program`], [`walk_data_division`], [`walk_procedure_division`], or [`walk_statement`].
pub trait AsgVisitor {
    fn visit_file_control(&mut self, _fc: &FileControlEntryAsg) {}
    fn visit_file_description(&mut self, _fd: &FileDescriptionAsg) {}
    fn visit_data_entry(&mut self, _data: &DataDivisionAsg, _entry: &DataEntry) {}
    fn visit_section(&mut self, _section: &SectionAsg) {}
    fn visit_paragraph(&mut self, _paragraph: &ParagraphAsg) {}
    fn visit_statement(&mut self, _stmt: &StatementAsg) {}
}

/// Walk an entire [`ProgramAsg`] in Environment → Data → Procedure order.
pub fn walk_program<V: AsgVisitor + ?Sized>(program: &ProgramAsg, visitor: &mut V) {
    walk_environment(&program.environment, visitor);
    walk_data_division(&program.data, visitor);
    walk_procedure_division(&program.procedure, visitor);
}

/// Walk all `FILE-CONTROL` entries in an [`EnvironmentDivisionAsg`].
pub fn walk_environment<V: AsgVisitor + ?Sized>(env: &EnvironmentDivisionAsg, visitor: &mut V) {
    for fc in &env.file_controls {
        visitor.visit_file_control(fc);
    }
}

/// Walk all file descriptions and data entries (recursively) in a [`DataDivisionAsg`].
pub fn walk_data_division<V: AsgVisitor + ?Sized>(data: &DataDivisionAsg, visitor: &mut V) {
    for fd in &data.file_descriptions {
        visitor.visit_file_description(fd);
        for &root in &fd.roots {
            walk_data_entry(data, root, visitor);
        }
    }
    for roots in [
        &data.working_storage_roots,
        &data.local_storage_roots,
        &data.linkage_roots,
        &data.communication_roots,
    ] {
        for &root in roots {
            walk_data_entry(data, root, visitor);
        }
    }
}

/// Recursively visit a [`DataEntry`] and all of its children (including level-88 conditions).
pub fn walk_data_entry<V: AsgVisitor + ?Sized>(
    data: &DataDivisionAsg,
    id: DataEntryId,
    visitor: &mut V,
) {
    let Some(entry) = data.entries.get(id.0) else {
        return;
    };
    visitor.visit_data_entry(data, entry);
    if let DataEntryKind::Group(group) = &entry.kind {
        for &child in &group.children {
            walk_data_entry(data, child, visitor);
        }
    }
}

/// Walk all sections, paragraphs, and nested statements in a [`ProcedureDivisionAsg`].
pub fn walk_procedure_division<V: AsgVisitor + ?Sized>(
    proc: &ProcedureDivisionAsg,
    visitor: &mut V,
) {
    for section in &proc.sections {
        visitor.visit_section(section);
        for stmt in &section.statements {
            walk_statement(stmt, visitor);
        }
    }
    for para in &proc.paragraphs {
        visitor.visit_paragraph(para);
        for stmt in &para.statements {
            walk_statement(stmt, visitor);
        }
    }
}

/// Recursively visit a [`StatementAsg`] and every nested statement across all clause branches.
pub fn walk_statement<V: AsgVisitor + ?Sized>(stmt: &StatementAsg, visitor: &mut V) {
    visitor.visit_statement(stmt);
    let d = &stmt.details;
    for list in [
        &d.then_statements,
        &d.else_statements,
        &d.nested_statements,
    ] {
        for child in list {
            walk_statement(child, visitor);
        }
    }
    for branch in &d.when_branches {
        for child in &branch.statements {
            walk_statement(child, visitor);
        }
    }
    for branch in &d.search_when_branches {
        for child in &branch.statements {
            walk_statement(child, visitor);
        }
    }
    for list in [
        &d.when_other_statements,
        &d.invalid_key_statements,
        &d.not_invalid_key_statements,
        &d.on_exception_statements,
        &d.not_on_exception_statements,
        &d.at_end_statements,
        &d.not_at_end_statements,
        &d.on_size_error_statements,
        &d.not_on_size_error_statements,
        &d.on_overflow_statements,
        &d.not_on_overflow_statements,
        &d.aux_nested_statements,
    ] {
        for child in list {
            walk_statement(child, visitor);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{analyze_str, ParseOptions};

    struct Collector {
        files: Vec<String>,
        data_names: Vec<String>,
        paragraphs: Vec<String>,
        stmt_types: Vec<String>,
    }

    impl AsgVisitor for Collector {
        fn visit_file_control(&mut self, fc: &FileControlEntryAsg) {
            self.files.push(fc.select_name.clone());
        }
        fn visit_data_entry(&mut self, _data: &DataDivisionAsg, entry: &DataEntry) {
            if let Some(name) = &entry.name {
                self.data_names.push(name.clone());
            }
        }
        fn visit_paragraph(&mut self, para: &ParagraphAsg) {
            self.paragraphs.push(para.name.clone());
        }
        fn visit_statement(&mut self, stmt: &StatementAsg) {
            self.stmt_types.push(stmt.stmt_type.clone());
        }
    }

    #[test]
    fn walks_all_divisions_and_nested_statement_clauses() {
        let cobol = r#"       IDENTIFICATION DIVISION.
       PROGRAM-ID. VISITTEST.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT CUST-FILE ASSIGN TO 'CUST.DAT'.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 WS-REC.
          05 WS-A PIC 9(4) VALUE 1.
             88 WS-A-ONE VALUE 1.
       PROCEDURE DIVISION.
       MAIN-PARA.
           IF WS-A-ONE
              ADD 1 TO WS-A
                 ON SIZE ERROR
                    DISPLAY 'OVERFLOW'
              END-ADD
           END-IF.
           STOP RUN.
"#;
        let program = analyze_str(cobol, "VISITTEST.cbl", &ParseOptions::default())
            .expect("analyze_str");
        let mut c = Collector {
            files: Vec::new(),
            data_names: Vec::new(),
            paragraphs: Vec::new(),
            stmt_types: Vec::new(),
        };
        walk_program(&program, &mut c);
        assert_eq!(c.files, vec!["CUST-FILE"]);
        assert_eq!(c.data_names, vec!["WS-REC", "WS-A", "WS-A-ONE"]);
        assert_eq!(c.paragraphs, vec!["MAIN-PARA"]);
        assert_eq!(c.stmt_types, vec!["IF", "ADD", "DISPLAY", "STOP"]);
    }
}
