use cobol_rs::{
    analyze_str,
    asg::{
        data_extractor::extract_data_division,
        procedure_extractor::{resolved_blocks, Operation},
        statement_asg::{ExitKind, OpenMode, StopKind},
    },
    MemoryCopybookResolver, ParseOptions,
};
use std::sync::Arc;

#[test]
fn include_sites_belong_to_expansions_not_filenames() {
    let mut members = MemoryCopybookResolver::new();
    members.insert("WRAPPER", "WRAPPER.cpy", "           COPY LEAF.");
    members.insert("LEAF", "LEAF.cpy", "           05 INNER-FIELD PIC X.");
    let options = ParseOptions {
        copybook_resolver: Some(Arc::new(members)),
        ..Default::default()
    };
    let program = analyze_str(
        "       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROVENANCE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
      * COPY LEAF.
       01 FIRST-REC.
           COPY WRAPPER.
       01 SECOND-REC.
           COPY LEAF.
       01 THIRD-REC.
           EXEC SQL INCLUDE LEAF END-EXEC.
       PROCEDURE DIVISION.
           GOBACK.",
        "demo.cbl",
        &options,
    )
    .unwrap();
    let data = extract_data_division(&program.data, "demo.cbl");
    assert_eq!(data.working_storage.len(), 3);
    for (root, expected) in data.working_storage.iter().zip([7, 9, 11]) {
        assert_eq!(root.location.include_line, None);
        let loc = &root.children[0].location;
        assert_eq!(loc.source_file.as_deref(), Some("LEAF.cpy"));
        assert_eq!(loc.start_line, 1);
        assert_eq!(loc.include_line, Some(expected));
    }
}

#[test]
fn typed_operands_cover_entry_branches_and_unresolved_hosts() {
    let program = analyze_str(
        "       IDENTIFICATION DIVISION.
       PROGRAM-ID. EVENTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 WS-IN PIC X.
       01 WS-OUT PIC X.
       01 WS-IND PIC 9.
       PROCEDURE DIVISION.
           OPEN INPUT IN-A IN-B OUTPUT OUT-A I-O UPDATES
               EXTEND LOG-FILE.
       MAIN-PARA.
           IF WS-IN = 'A'
               DELETE UPDATES RECORD
               MOVE WS-IN TO WS-OUT
           END-IF
           EXEC SQL
               SELECT ':FAKE' INTO :WS-OUT:WS-IND FROM T
               WHERE COL = :MISSING
           END-EXEC
           GOBACK.",
        "io.cbl",
        &ParseOptions::default(),
    )
    .unwrap();
    let data = extract_data_division(&program.data, "io.cbl");
    let blocks: Vec<_> = resolved_blocks(&program.procedure, &data).collect();
    let entry = blocks.iter().find(|b| b.name.is_none()).unwrap();
    let Operation::Open(files) = &entry.statements[0].operation else {
        panic!("missing OPEN")
    };
    assert_eq!(
        files,
        &[
            (OpenMode::Input, "IN-A".into()),
            (OpenMode::Input, "IN-B".into()),
            (OpenMode::Output, "OUT-A".into()),
            (OpenMode::InputOutput, "UPDATES".into()),
            (OpenMode::Extend, "LOG-FILE".into())
        ]
    );
    let body = &blocks
        .iter()
        .find(|b| b.name.as_deref() == Some("MAIN-PARA"))
        .unwrap()
        .statements;
    assert!(matches!(&body[1].operation,Operation::Delete{file:Some(name)} if name=="UPDATES"));
    assert_eq!(
        body[2].source_field_ids,
        [data.working_storage[0].id.clone()]
    );
    assert_eq!(
        body[2].target_field_ids,
        [data.working_storage[1].id.clone()]
    );
    let Operation::Sql { hosts } = &body[3].operation else {
        panic!("missing SQL")
    };
    assert_eq!(hosts.len(), 3);
    assert_eq!(
        hosts[0].field_id.as_ref(),
        Some(&data.working_storage[1].id)
    );
    assert_eq!(
        hosts[1].field_id.as_ref(),
        Some(&data.working_storage[2].id)
    );
    assert_eq!(hosts[2].name, "MISSING");
    assert!(hosts[2].field_id.is_none());
}

#[test]
fn corresponding_is_a_statement_modifier() {
    let p = analyze_str(
        "       IDENTIFICATION DIVISION.
       PROGRAM-ID. MODIFIERS.
       PROCEDURE DIVISION.
           ADD CORRESPONDING FROM-REC TO TO-REC
           SUBTRACT CORRESPONDING FROM-REC FROM TO-REC
           MOVE CORRESPONDING FROM-REC TO TO-REC
           MOVE FROM-REC TO TO-REC
           GOBACK.",
        "mod.cbl",
        &ParseOptions::default(),
    )
    .unwrap();
    let data = extract_data_division(&p.data, "mod.cbl");
    let entry = resolved_blocks(&p.procedure, &data).next().unwrap();
    assert_eq!(
        entry
            .statements
            .iter()
            .map(|s| s.corresponding)
            .collect::<Vec<_>>(),
        [true, true, true, false, false]
    );
}

#[test]
fn stop_exit_and_cics_commands_are_typed_in_statement_details() {
    let p = analyze_str(
        "       IDENTIFICATION DIVISION.
       PROGRAM-ID. TERMINALS.
       PROCEDURE DIVISION.
       MAIN.
           IF WS-FLAG = 'A'
               STOP 'BAD'
           ELSE
               STOP RUN
           END-IF
           EXEC CICS HANDLE ABEND LABEL(ERR) END-EXEC
           EXEC CICS SEND TEXT FROM('EXEC CICS RETURN') END-EXEC
           EXEC CICS RETURN END-EXEC
           EXIT PROGRAM.
       LEAVE-HERE.
           EXIT.",
        "term.cbl",
        &ParseOptions::default(),
    )
    .unwrap();
    let main = &p.procedure.paragraphs[0].statements;
    assert_eq!(
        main[0].details.then_statements[0].details.stop_kind,
        Some(StopKind::Literal)
    );
    assert_eq!(
        main[0].details.else_statements[0].details.stop_kind,
        Some(StopKind::Run)
    );
    assert_eq!(
        main[1].details.cics_commands,
        vec!["HANDLE", "SEND", "RETURN"]
    );
    assert_eq!(main[2].details.exit_kind, Some(ExitKind::Program));
    let leave = &p.procedure.paragraphs[1].statements;
    assert_eq!(leave[0].details.exit_kind, Some(ExitKind::Plain));
}

#[test]
fn table_subscript_followed_by_reference_modifier_parses_strictly() {
    let p = analyze_str(
        "       IDENTIFICATION DIVISION.
       PROGRAM-ID. REFMODSLL.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  WS-TABLE.
           05 WS-ITEM PIC X(10) OCCURS 5 TIMES.
       01  WS-IDX-TAB.
           05 WS-IDX PIC X(4) OCCURS 5 TIMES.
       01  WS-POS PIC 9(4).
       01  WS-OUT PIC X(10).
       PROCEDURE DIVISION.
       MAIN.
           IF WS-ITEM (1) (1 : 4) = 'ABCD'
               MOVE WS-ITEM (WS-POS) (2 : ) TO WS-OUT
           END-IF
           MOVE WS-ITEM (FUNCTION LENGTH (WS-IDX (1) (1 : 2))) TO WS-OUT
           GOBACK.",
        "refmod.cbl",
        &ParseOptions::default(),
    )
    .unwrap();
    assert_eq!(p.program_id, "REFMODSLL");
    let data = extract_data_division(&p.data, "refmod.cbl");
    let main = resolved_blocks(&p.procedure, &data).next().unwrap();
    assert!(main
        .statements
        .iter()
        .any(|s| s.verb == "IF" && !s.source_field_ids.is_empty()));
}
