use wasm_bindgen::prelude::*;

/// Parse COBOL source and copybooks (as a JSON map) into canonical IR v3 JSON.
#[wasm_bindgen]
pub fn parse_cobol(
    source: &str,
    source_name: &str,
    copybooks_json: &str,
    format: &str,
    ignore_syntax_errors: bool,
) -> Result<String, JsValue> {
    crate::parse_source_with_copybooks_json(
        source,
        source_name,
        copybooks_json,
        format,
        ignore_syntax_errors,
    )
    .map_err(|e| JsValue::from_str(&e))
}
