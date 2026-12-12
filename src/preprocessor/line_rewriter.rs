use super::line_reader::{CobolLine, LineType};

const COMMENT_TAG: &str = "*>";
const COMMENT_ENTRY_TAG: &str = "*>CE";
const TRIGGERS_START: [&str; 6] = [
    "AUTHOR.",
    "INSTALLATION.",
    "DATE-WRITTEN.",
    "DATE-COMPILED.",
    "SECURITY.",
    "REMARKS.",
];
const TRIGGERS_END: [&str; 9] = [
    "PROGRAM-ID.",
    "AUTHOR.",
    "INSTALLATION.",
    "DATE-WRITTEN.",
    "DATE-COMPILED.",
    "SECURITY.",
    "ENVIRONMENT",
    "DATA.",
    "PROCEDURE.",
];

pub struct SerializationResult {
    pub code: String,
    pub line_map: Vec<usize>,
}

/// Normalize lines (indicator processing, inline comment normalization, dialect
/// clause normalization, comment-entry marking) and serialize with a 1-indexed
/// physical line map matching `CobolLineWriterImpl.serializeWithLineMap`.
pub fn rewrite_and_serialize(lines: Vec<CobolLine>) -> SerializationResult {
    let indicator_processed = process_indicators(&lines);
    let inline_normalized = normalize_inline_comments(indicator_processed);
    let dialect_normalized = normalize_dialect_clauses(inline_normalized);
    let comment_marked = mark_comment_entries(dialect_normalized);
    serialize_with_line_map(&comment_marked)
}

fn process_indicators(lines: &[CobolLine]) -> Vec<CobolLine> {
    lines
        .iter()
        .enumerate()
        .map(|(idx, line)| {
            let predecessor = idx.checked_sub(1).and_then(|p| lines.get(p));
            let successor = lines.get(idx + 1);
            process_indicator_line(line, predecessor, successor)
        })
        .collect()
}

fn process_indicator_line(
    line: &CobolLine,
    predecessor: Option<&CobolLine>,
    successor: Option<&CobolLine>,
) -> CobolLine {
    let next_is_cont = successor.is_some_and(|s| s.line_type == LineType::Continuation);
    let content_area = line.content_area();
    let trimmed_content = if !next_is_cont || !is_ending_with_open_literal(line) {
        right_trim_content_area(&content_area)
    } else {
        content_area
    };

    match line.line_type {
        LineType::Debug => line.with_indicator_and_content(" ", &trimmed_content),
        LineType::Continuation => {
            if trimmed_content.is_empty() {
                line.with_indicator_and_content(" ", "")
            } else if let Some(pred) = predecessor.filter(|p| {
                let orig = p.content_area_original();
                orig.ends_with('"') || orig.ends_with('\'')
            }) {
                let _ = pred;
                let leading_trimmed = trimmed_content.trim_start();
                if leading_trimmed.starts_with('"') || leading_trimmed.starts_with('\'') {
                    line.with_indicator_and_content(" ", &leading_trimmed[1..])
                } else {
                    line.with_indicator_and_content(" ", leading_trimmed)
                }
            } else if predecessor.is_some_and(is_ending_with_open_literal) {
                let leading_trimmed = trimmed_content.trim_start();
                if leading_trimmed.starts_with('"') || leading_trimmed.starts_with('\'') {
                    line.with_indicator_and_content(" ", &leading_trimmed[1..])
                } else {
                    line.with_indicator_and_content(" ", &trimmed_content)
                }
            } else if predecessor.is_some_and(|p| {
                let ca = p.content_area();
                ca.ends_with('"') || ca.ends_with('\'')
            }) {
                line.with_indicator_and_content(
                    " ",
                    &format!(" {}", trimmed_content.trim_start()),
                )
            } else {
                line.with_indicator_and_content(" ", trimmed_content.trim_start())
            }
        }
        LineType::Comment => line.with_indicator_and_content("*> ", &trimmed_content),
        LineType::CompilerDirective => line.with_indicator_and_content(" ", ""),
        LineType::Normal => line.with_indicator_and_content(" ", &trimmed_content),
    }
}

fn is_ending_with_open_literal(line: &CobolLine) -> bool {
    let orig = line.content_area_original();
    let stripped = remove_string_literals(&orig);
    stripped.contains('"') || stripped.contains('\'')
}

/// Remove balanced `"..."` and `'...'` literals (including doubled quote escapes)
/// matching `CobolLineIndicatorProcessorImpl.removeStringLiterals`.
fn remove_string_literals(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < bytes.len() {
        let q = bytes[i];
        if q == b'"' || q == b'\'' {
            let start = i;
            i += 1;
            let mut closed = false;
            while i < bytes.len() {
                if bytes[i] == q {
                    if i + 1 < bytes.len() && bytes[i + 1] == q {
                        i += 2;
                        continue;
                    }
                    i += 1;
                    closed = true;
                    break;
                } else if (bytes[i] == b'"' || bytes[i] == b'\'')
                    && i + 1 < bytes.len()
                    && bytes[i + 1] == bytes[i]
                {
                    i += 2;
                    continue;
                }
                i += 1;
            }
            if !closed {
                out.push_str(&s[start..]);
                break;
            }
        } else {
            let ch = s[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out
}

fn right_trim_content_area(content: &str) -> String {
    let trimmed = content.trim_end();
    if let Some(last) = trimmed.chars().last() {
        if last == ',' || last == ';' {
            return format!("{trimmed} ");
        }
    }
    trimmed.to_owned()
}

fn normalize_inline_comments(lines: Vec<CobolLine>) -> Vec<CobolLine> {
    lines
        .into_iter()
        .map(|line| {
            let content = line.content_area();
            if has_denormalized_inline_comment(&content) {
                let updated = content.replace(COMMENT_TAG, "*> ");
                line.with_content(&updated)
            } else {
                line
            }
        })
        .collect()
}

fn has_denormalized_inline_comment(content: &str) -> bool {
    let bytes = content.as_bytes();
    for i in 0..bytes.len().saturating_sub(2) {
        if bytes[i] == b'*' && bytes[i + 1] == b'>' && bytes[i + 2] != b' ' {
            return true;
        }
    }
    false
}

fn normalize_dialect_clauses(lines: Vec<CobolLine>) -> Vec<CobolLine> {
    lines
        .into_iter()
        .map(|line| {
            if line.line_type == LineType::Comment {
                return line;
            }
            let content = line.content_area();
            if content.contains("DATA") || content.contains("data") {
                let step1 = replace_word_triple(&content, "DATA", "RECORDS", "IS", "ARE");
                let step2 = replace_word_triple(&step1, "DATA", "RECORD", "ARE", "IS ");
                if step2 != content {
                    return line.with_content(&step2);
                }
            }
            line
        })
        .collect()
}

/// Case-insensitively replace `\b<w1>(\s+)<w2>(\s+)<w3>\b` with `<w1>$1<w2>$2<rep3>`.
fn replace_word_triple(input: &str, w1: &str, w2: &str, w3: &str, rep3: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    while i < bytes.len() {
        let is_boundary = i == 0 || !is_word_byte(bytes[i - 1]);
        if is_boundary
            && bytes[i..].len() >= w1.len()
            && input[i..i + w1.len()].eq_ignore_ascii_case(w1)
        {
            let after_w1 = i + w1.len();
            let ws1_end = skip_ascii_ws(bytes, after_w1);
            if ws1_end > after_w1
                && bytes[ws1_end..].len() >= w2.len()
                && input[ws1_end..ws1_end + w2.len()].eq_ignore_ascii_case(w2)
            {
                let after_w2 = ws1_end + w2.len();
                let ws2_end = skip_ascii_ws(bytes, after_w2);
                if ws2_end > after_w2
                    && bytes[ws2_end..].len() >= w3.len()
                    && input[ws2_end..ws2_end + w3.len()].eq_ignore_ascii_case(w3)
                {
                    let after_w3 = ws2_end + w3.len();
                    if after_w3 == bytes.len() || !is_word_byte(bytes[after_w3]) {
                        out.push_str(w1);
                        out.push_str(&input[after_w1..ws1_end]);
                        out.push_str(w2);
                        out.push_str(&input[after_w2..ws2_end]);
                        out.push_str(rep3);
                        i = after_w3;
                        continue;
                    }
                }
            }
        }
        let ch = input[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn skip_ascii_ws(bytes: &[u8], mut idx: usize) -> usize {
    while idx < bytes.len() && bytes[idx].is_ascii_whitespace() {
        idx += 1;
    }
    idx
}

fn mark_comment_entries(lines: Vec<CobolLine>) -> Vec<CobolLine> {
    let mut found_in_prev = false;
    let mut in_comment_entry = false;
    let mut result = Vec::with_capacity(lines.len());

    for line in lines {
        let found_in_curr = starts_with_trigger(&line, &TRIGGERS_START);
        let processed = if line.format.is_comment_entry_multiline() {
            if found_in_curr {
                escape_comment_entry(&line)
            } else if found_in_prev || in_comment_entry {
                let area_a_empty = line.content_area_a.trim().is_empty();
                in_comment_entry = line.line_type == LineType::Comment || area_a_empty;
                if in_comment_entry {
                    line.with_indicator("*>CE ")
                } else {
                    line
                }
            } else {
                line
            }
        } else if found_in_curr {
            escape_comment_entry(&line)
        } else {
            line
        };
        found_in_prev = found_in_curr;
        result.push(processed);
    }

    let _ = TRIGGERS_END;
    result
}

fn starts_with_trigger(line: &CobolLine, triggers: &[&str]) -> bool {
    let upper = line.content_area().to_ascii_uppercase();
    let trimmed = upper.trim();
    triggers.iter().any(|t| trimmed.starts_with(t))
}

fn escape_comment_entry(line: &CobolLine) -> CobolLine {
    let content = line.content_area();
    let ws_end = content
        .find(|c: char| c != ' ' && c != '\t')
        .unwrap_or(content.len());
    let rest = &content[ws_end..];
    let rest_upper = rest.to_ascii_uppercase();
    for trigger in TRIGGERS_START {
        if rest_upper.starts_with(trigger) && rest.len() > trigger.len() {
            let ws = &content[..ws_end];
            let trig_orig = &rest[..trigger.len()];
            let comment = &rest[trigger.len()..];
            let new_content = format!("{ws}{trig_orig} {COMMENT_ENTRY_TAG}{comment}");
            return line.with_content(&new_content);
        }
    }
    line.clone()
}

fn serialize_with_line_map(lines: &[CobolLine]) -> SerializationResult {
    let mut sb = String::new();
    let mut map = Vec::with_capacity(lines.len() + 1);
    map.push(0); // 1-indexed padding

    for line in lines {
        if line.line_type != LineType::Continuation {
            if line.number > 0 {
                sb.push('\n');
            }
            sb.push_str(line.format.blank_sequence_area());
            sb.push_str(&line.indicator_area);
            map.push(line.number + 1);
        }
        sb.push_str(&line.content_area());
    }

    SerializationResult {
        code: sb,
        line_map: map,
    }
}
