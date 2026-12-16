use super::{collect_nested, file_records, map_statement, StatementIr};
use crate::asg::{
    data_extractor::ExtractedDataDivision, procedure::ProcedureDivisionAsg,
    statement_asg::OpenMode, symbols::SymbolTable, SourceLocation,
};

/// A host reference is retained even when it cannot be uniquely resolved.
#[derive(Debug)]
pub struct SqlHost {
    pub name: String,
    pub field_id: Option<String>,
}

/// Typed operands for data access. Other verbs still expose their names and field IDs.
#[derive(Debug)]
pub enum Operation {
    Open(Vec<(OpenMode, String)>),
    Delete {
        file: Option<String>,
    },
    Read {
        file: Option<String>,
        into: Option<String>,
    },
    Write {
        record: Option<String>,
        from: Option<String>,
        rewrite: bool,
    },
    Move {
        reference_modified: bool,
    },
    Call,
    Sql {
        hosts: Vec<SqlHost>,
    },
    Other,
}

#[derive(Debug)]
pub struct ResolvedStatement {
    pub verb: String,
    /// MOVE, ADD and SUBTRACT can all use name-based group correspondence.
    pub corresponding: bool,
    pub operation: Operation,
    pub location: SourceLocation,
    pub source_field_ids: Vec<String>,
    pub target_field_ids: Vec<String>,
}

/// A paragraph, a section body, or the unnamed procedure entry. Statements
/// are flattened in preorder, including conditionals and exception branches.
#[derive(Debug)]
pub struct ResolvedBlock {
    pub name: Option<String>,
    pub section: Option<String>,
    pub location: SourceLocation,
    pub statements: Vec<ResolvedStatement>,
}

/// Resolve COBOL roles without serializing or deserializing the procedure IR.
/// This is a syntactic inventory, not an execution order.
pub fn resolved_blocks<'a>(
    procedure: &'a ProcedureDivisionAsg,
    data: &'a ExtractedDataDivision,
) -> impl Iterator<Item = ResolvedBlock> + 'a {
    let records = file_records(data);
    let paragraphs = procedure.paragraphs.iter().map(|p| {
        (
            Some(&p.name),
            p.section_parent.as_ref(),
            &p.location,
            &p.statements,
        )
    });
    let sections = procedure
        .sections
        .iter()
        .map(|s| (Some(&s.name), None, &s.location, &s.statements));
    let entry = procedure
        .top_level_statements
        .first()
        .map(|s| (None, None, &s.location, &procedure.top_level_statements));
    paragraphs
        .chain(sections)
        .chain(entry)
        .map(move |(name, section, location, body)| {
            let mut statements = Vec::new();
            for stmt in body {
                let mapped = map_statement(stmt, &data.symbol_table, &records);
                let mut nested = Vec::new();
                collect_nested(&mapped, &mut nested);
                statements.extend(nested.into_iter().map(|s| resolve(s, &data.symbol_table)));
            }
            ResolvedBlock {
                name: name.cloned(),
                section: section.cloned(),
                location: location.clone(),
                statements,
            }
        })
}

fn resolve(stmt: &StatementIr, symbols: &SymbolTable) -> ResolvedStatement {
    let operation = match stmt.stmt_type.as_str() {
        "OPEN" => Operation::Open(stmt.open_files.clone()),
        "DELETE" => Operation::Delete {
            file: stmt.file.clone(),
        },
        "READ" => Operation::Read {
            file: stmt.file.clone(),
            into: stmt.into.clone(),
        },
        "WRITE" | "REWRITE" => Operation::Write {
            record: stmt.record.clone(),
            from: stmt.from_expr.clone(),
            rewrite: stmt.stmt_type == "REWRITE",
        },
        "MOVE" => Operation::Move {
            reference_modified: !stmt.ref_modifications.is_empty(),
        },
        "CALL" => Operation::Call,
        "EXEC_SQL" => Operation::Sql {
            hosts: sql_hosts(
                stmt.raw_payload.as_deref().unwrap_or(&stmt.raw_text),
                symbols,
            ),
        },
        _ => Operation::Other,
    };
    ResolvedStatement {
        verb: stmt.stmt_type.clone(),
        corresponding: stmt.is_corresponding,
        operation,
        location: stmt.location.clone(),
        source_field_ids: stmt.source_field_ids.clone(),
        target_field_ids: stmt.target_field_ids.clone(),
    }
}

// SQL is an opaque embedded language here. Only recognize host identifiers
// and adjacent indicators outside strings, delimited identifiers and comments.
fn sql_hosts(mut text: &str, symbols: &SymbolTable) -> Vec<SqlHost> {
    let mut hosts = Vec::new();
    while let Some(ch) = text.chars().next() {
        text = &text[ch.len_utf8()..];
        match ch {
            '\'' | '"' => text = text.split_once(ch).map_or("", |(_, tail)| tail),
            '-' if text.starts_with('-') => {
                text = text.split_once('\n').map_or("", |(_, tail)| tail)
            }
            '/' if text.starts_with('*') => {
                text = text[1..].split_once("*/").map_or("", |(_, tail)| tail)
            }
            ':' if text.starts_with(':') => text = &text[1..],
            ':' => {
                let len = text
                    .find(|c: char| !c.is_ascii_alphanumeric() && !"-_#@$.".contains(c))
                    .unwrap_or(text.len());
                let name = text[..len].trim_end_matches('.');
                if !name.is_empty() {
                    let chain: Vec<_> = name.rsplit('.').collect();
                    hosts.push(SqlHost {
                        name: name.to_string(),
                        field_id: symbols.unique_field_id(&chain).map(str::to_owned),
                    });
                }
                text = &text[len..];
            }
            _ => (),
        }
    }
    hosts
}
