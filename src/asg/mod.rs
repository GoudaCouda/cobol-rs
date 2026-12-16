pub mod auditor;
pub mod data;
pub mod data_extractor;
pub mod environment;
pub mod expr;
pub mod procedure;
pub mod procedure_extractor;
pub mod statement_asg;
pub mod symbols;
pub mod visitor;

use crate::preprocessor::SourceMap;
use antlr4rust::{parser_rule_context::ParserRuleContext, token::Token};
use serde_json::{json, Value};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SourceLocation {
    /// Primary COPY or SQL INCLUDE line, including for nested expansions.
    pub include_line: Option<usize>,
    pub start_line: usize,
    pub end_line: usize,
    pub start_column: usize,
    pub end_column: usize,
    pub source_file: Option<String>,
}

impl SourceLocation {
    pub fn from_ctx<'input, C>(ctx: &C, source_map: &SourceMap) -> Self
    where
        C: ParserRuleContext<'input> + ?Sized,
    {
        let start = ctx.start();
        let stop = ctx.stop();
        let p_start_line = start.get_line().max(0) as usize;
        let p_start_col = start.get_column().max(0) as usize;
        let p_end_line = stop.get_line().max(0) as usize;
        let p_end_col = stop.get_column().max(0) as usize;

        if !source_map.entries.is_empty() {
            let start_loc = source_map.resolve(p_start_line, p_start_col);
            let end_loc = source_map.resolve(p_end_line, p_end_col);
            Self {
                include_line: start_loc.include_line,
                start_line: start_loc.line,
                end_line: end_loc.line,
                start_column: start_loc.column,
                end_column: end_loc.column,
                source_file: if start_loc.source_file.is_empty() {
                    None
                } else {
                    Some(start_loc.source_file)
                },
            }
        } else {
            Self {
                include_line: None,
                start_line: p_start_line,
                end_line: p_end_line,
                start_column: p_start_col,
                end_column: p_end_col,
                source_file: if source_map.primary_source_file.is_empty() {
                    None
                } else {
                    Some(source_map.primary_source_file.clone())
                },
            }
        }
    }

    pub fn to_json(&self) -> Value {
        let mut obj = json!({
            "startLine": self.start_line,
            "endLine": self.end_line,
            "startColumn": self.start_column,
            "endColumn": self.end_column,
        });
        if let Some(file) = &self.source_file {
            obj["sourceFile"] = json!(file);
        }
        obj
    }
}

/// Extract normalized source text between `ctx.start()` and `ctx.stop()`,
/// matching `CobolTextCleaner.cleanContextText`.
pub fn clean_context_text<'input, C>(ctx: &C, code: &str) -> String
where
    C: ParserRuleContext<'input> + ?Sized,
{
    let a = ctx.start().get_start();
    let b = ctx.stop().get_stop();
    if a >= 0 && b >= a {
        let a_idx = a as usize;
        let b_idx = b as usize;
        if let Some(slice) = char_range(code, a_idx, b_idx) {
            return slice.split_whitespace().collect::<Vec<_>>().join(" ");
        }
    }
    ctx.get_text().split_whitespace().collect::<Vec<_>>().join(" ")
}

fn char_range(s: &str, start_char: usize, stop_char_inclusive: usize) -> Option<&str> {
    if s.is_ascii() {
        return s.get(start_char..=stop_char_inclusive);
    }
    let start_byte = s.char_indices().nth(start_char).map(|(i, _)| i)?;
    let end_byte = s
        .char_indices()
        .nth(stop_char_inclusive + 1)
        .map_or(s.len(), |(i, _)| i);
    s.get(start_byte..end_byte)
}
