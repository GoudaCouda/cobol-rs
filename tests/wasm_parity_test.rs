use cobol_rs::parse_source_with_copybooks_json;
use serde_json::Value;

#[test]
fn parses_copybooks_json_by_stem_basename_and_relative_path() {
    let source = r#"       IDENTIFICATION DIVISION.
       PROGRAM-ID. CPYTEST.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           COPY CUSTCPY.
       PROCEDURE DIVISION.
       MAIN-PARA.
           STOP RUN.
"#;
    let copybooks_json = serde_json::json!({
        "copy/CUSTCPY.cpy": "       01 WS-CUST-REC.\n           05 WS-CUST-ID PIC X(10).\n"
    })
    .to_string();

    let raw = parse_source_with_copybooks_json(source, "CPYTEST.cbl", &copybooks_json, "FIXED", false)
        .expect("should resolve copy/CUSTCPY.cpy for COPY CUSTCPY");
    let ir: Value = serde_json::from_str(&raw).expect("valid IR v3 JSON");

    assert_eq!(ir["irSchemaVersion"], 3);
    assert_eq!(ir["programId"], "CPYTEST");

    let ws = ir["dataDictionary"]["workingStorageSection"]
        .as_array()
        .expect("workingStorageSection array");
    assert_eq!(ws.len(), 1);
    assert_eq!(ws[0]["name"], "WS-CUST-REC");
    let source_file = ws[0]["location"]["sourceFile"]
        .as_str()
        .expect("sourceFile string");
    assert!(
        source_file == "copy/CUSTCPY.cpy" || source_file == "CUSTCPY.cpy",
        "unexpected sourceFile: {source_file}"
    );
}

#[test]
fn verifies_ir_v3_byte_offset_redefines_occurs_and_comp3_geometry() {
    let source = r#"       IDENTIFICATION DIVISION.
       PROGRAM-ID. GEOMTEST.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 REC.
           05 AMT PIC S9(7) COMP-3.
               88 AMT-ZERO VALUE 0.
           05 ARR OCCURS 3 TIMES PIC X(4).
           05 ARR-ALT REDEFINES ARR PIC 9(12).
       PROCEDURE DIVISION.
       MAIN-PARA.
           STOP RUN.
"#;

    let raw = parse_source_with_copybooks_json(source, "GEOMTEST.cbl", "", "FIXED", false)
        .expect("should parse geometry test program");
    let ir: Value = serde_json::from_str(&raw).expect("valid IR v3 JSON");

    let ws = ir["dataDictionary"]["workingStorageSection"]
        .as_array()
        .expect("workingStorageSection");
    assert_eq!(ws.len(), 1);

    let rec = &ws[0];
    assert_eq!(rec["name"], "REC");
    assert_eq!(rec["byteOffset"], 0);
    assert_eq!(rec["relativeOffset"], 0);
    assert_eq!(rec["byteLength"], 16);

    let children = rec["children"].as_array().expect("REC children");
    assert_eq!(children.len(), 3);

    let amt = &children[0];
    assert_eq!(amt["name"], "AMT");
    assert_eq!(amt["byteOffset"], 0);
    assert_eq!(amt["relativeOffset"], 0);
    assert_eq!(amt["byteLength"], 4);
    assert_eq!(amt["elementByteLength"], 4);
    assert_eq!(amt["logicalType"], "Signed Integer(7) Packed");
    let conds = amt["conditions88"].as_array().expect("conditions88");
    assert_eq!(conds.len(), 1);
    assert_eq!(conds[0]["name"], "AMT-ZERO");

    let arr = &children[1];
    assert_eq!(arr["name"], "ARR");
    assert_eq!(arr["byteOffset"], 4);
    assert_eq!(arr["relativeOffset"], 4);
    assert_eq!(arr["byteLength"], 12);
    assert_eq!(arr["elementByteLength"], 4);
    assert_eq!(arr["logicalType"], "Alphanumeric (4 chars)");

    let arr_alt = &children[2];
    assert_eq!(arr_alt["name"], "ARR-ALT");
    assert_eq!(arr_alt["byteOffset"], 4);
    assert_eq!(arr_alt["relativeOffset"], 4);
    assert_eq!(arr_alt["byteLength"], 12);
    assert_eq!(arr_alt["elementByteLength"], 12);
    assert_eq!(arr_alt["redefines"], "ARR");
    assert_eq!(arr_alt["logicalType"], "Numeric Display (12 digits)");
}

#[test]
fn verifies_call_and_exec_cics_link_statements_in_ir() {
    let source = r#"       IDENTIFICATION DIVISION.
       PROGRAM-ID. CALLTEST.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 WS-ARG PIC X(8).
       PROCEDURE DIVISION.
       MAIN-PARA.
           CALL 'SUBPGM' USING WS-ARG.
           EXEC CICS
               LINK PROGRAM('CICSPROG')
           END-EXEC.
           STOP RUN.
"#;

    let raw = parse_source_with_copybooks_json(source, "CALLTEST.cbl", "{}", "fixed", false)
        .expect("should parse CALL and EXEC CICS statements");
    let ir: Value = serde_json::from_str(&raw).expect("valid IR v3 JSON");

    let paras = ir["paragraphs"].as_array().expect("paragraphs");
    assert_eq!(paras.len(), 1);
    let stmts = paras[0]["statements"].as_array().expect("statements");
    assert_eq!(stmts.len(), 3);

    assert_eq!(stmts[0]["type"], "CALL");
    assert_eq!(stmts[0]["program"], "'SUBPGM'");

    assert_eq!(stmts[1]["type"], "EXEC_CICS");
    assert_eq!(stmts[1]["subsystem"], "CICS");
    let payload = stmts[1]["rawPayload"]
        .as_str()
        .expect("EXEC_CICS rawPayload");
    assert!(
        payload.contains("LINK PROGRAM('CICSPROG')"),
        "unexpected EXEC_CICS payload: {payload}"
    );
}

#[test]
fn rejects_invalid_format_malformed_copybooks_json_and_cyclic_copy() {
    let simple_src = r#"       IDENTIFICATION DIVISION.
       PROGRAM-ID. ERRTEST.
       PROCEDURE DIVISION.
       MAIN-PARA.
           STOP RUN.
"#;

    let bad_fmt = parse_source_with_copybooks_json(simple_src, "ERR.cbl", "", "FREE", false)
        .expect_err("invalid format should fail");
    assert!(
        bad_fmt.contains("invalid source format 'FREE'"),
        "unexpected format error: {bad_fmt}"
    );

    let bad_json =
        parse_source_with_copybooks_json(simple_src, "ERR.cbl", "{not-valid-json", "FIXED", false)
            .expect_err("malformed copybooks_json should fail");
    assert!(!bad_json.is_empty(), "expected non-empty JSON parse error");

    let cyclic_src = r#"       IDENTIFICATION DIVISION.
       PROGRAM-ID. CYCTEST.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           COPY LOOPA.
       PROCEDURE DIVISION.
       MAIN-PARA.
           STOP RUN.
"#;
    let cyclic_json = serde_json::json!({
        "LOOPA.cpy": "           COPY LOOPB.\n",
        "LOOPB.cpy": "           COPY LOOPA.\n"
    })
    .to_string();

    let cyclic_err =
        parse_source_with_copybooks_json(cyclic_src, "CYCTEST.cbl", &cyclic_json, "FIXED", false)
            .expect_err("cyclic COPY should fail");
    assert!(
        cyclic_err.contains("cyclic COPY"),
        "unexpected cyclic error: {cyclic_err}"
    );
}
