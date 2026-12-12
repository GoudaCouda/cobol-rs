use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceFormat {
    Fixed,
    Variable,
    Tandem,
}

impl SourceFormat {
    pub fn from_arg(value: &str) -> Result<Self, String> {
        match value.to_ascii_uppercase().as_str() {
            "FIXED" => Ok(Self::Fixed),
            "VARIABLE" => Ok(Self::Variable),
            "TANDEM" => Ok(Self::Tandem),
            _ => Err(format!(
                "Unknown format '{value}'. Valid: FIXED, TANDEM, VARIABLE"
            )),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Fixed => "FIXED",
            Self::Variable => "VARIABLE",
            Self::Tandem => "TANDEM",
        }
    }

    pub fn is_comment_entry_multiline(self) -> bool {
        matches!(self, Self::Fixed | Self::Variable)
    }

    pub fn blank_sequence_area(self) -> &'static str {
        match self {
            Self::Tandem => "",
            Self::Fixed | Self::Variable => "      ",
        }
    }
}

impl fmt::Display for SourceFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineType {
    Normal,
    Comment,
    Continuation,
    Debug,
    CompilerDirective,
}

#[derive(Clone, Debug)]
pub struct CobolLine {
    #[allow(dead_code)]
    pub sequence_area: String,
    pub indicator_area: String,
    pub content_area_a: String,
    pub content_area_b: String,
    pub content_area_a_original: String,
    pub content_area_b_original: String,
    #[allow(dead_code)]
    pub comment_area: String,
    pub format: SourceFormat,
    pub number: usize,
    pub line_type: LineType,
}

impl CobolLine {
    pub fn content_area(&self) -> String {
        let mut out =
            String::with_capacity(self.content_area_a.len() + self.content_area_b.len());
        out.push_str(&self.content_area_a);
        out.push_str(&self.content_area_b);
        out
    }

    pub fn content_area_original(&self) -> String {
        let mut out = String::with_capacity(
            self.content_area_a_original.len() + self.content_area_b_original.len(),
        );
        out.push_str(&self.content_area_a_original);
        out.push_str(&self.content_area_b_original);
        out
    }

    pub fn with_indicator_and_content(&self, indicator: &str, content: &str) -> Self {
        let (a, b) = split_content_area(content);
        let mut copy = self.clone();
        copy.indicator_area = indicator.to_owned();
        copy.content_area_a = a;
        copy.content_area_b = b;
        copy
    }

    pub fn with_content(&self, content: &str) -> Self {
        let (a, b) = split_content_area(content);
        let mut copy = self.clone();
        copy.content_area_a = a;
        copy.content_area_b = b;
        copy
    }

    pub fn with_indicator(&self, indicator: &str) -> Self {
        let mut copy = self.clone();
        copy.indicator_area = indicator.to_owned();
        copy
    }
}

fn split_content_area(content: &str) -> (String, String) {
    let mut chars = content.char_indices();
    if let Some((idx, _)) = chars.nth(4) {
        (content[..idx].to_owned(), content[idx..].to_owned())
    } else {
        (content.to_owned(), String::new())
    }
}

fn is_indicator_char(c: char) -> bool {
    matches!(c, ' ' | '*' | '/' | '-' | '$' | 'D' | 'd')
}

fn determine_type(indicator: &str) -> LineType {
    match indicator {
        "D" | "d" => LineType::Debug,
        "-" => LineType::Continuation,
        "*" | "/" => LineType::Comment,
        "$" => LineType::CompilerDirective,
        _ => LineType::Normal,
    }
}

/// Slice a UTF-8 string by char indices `[start..end]`, matching Java's `String.substring`.
fn char_slice(s: &str, start: usize, end: Option<usize>) -> String {
    let start_byte = s
        .char_indices()
        .nth(start)
        .map_or(s.len(), |(idx, _)| idx);
    let end_byte = match end {
        Some(e) => s.char_indices().nth(e).map_or(s.len(), |(idx, _)| idx),
        None => s.len(),
    };
    if start_byte >= end_byte {
        String::new()
    } else {
        s[start_byte..end_byte].to_owned()
    }
}

/// Parse a single physical COBOL source line according to `format`.
pub fn parse_line(line: &str, line_number: usize, format: SourceFormat) -> Result<CobolLine, String> {
    let char_len = line.chars().count();
    let (sequence_area, indicator_area, content_area_a, content_area_b, comment_area) = match format
    {
        SourceFormat::Fixed => {
            if char_len <= 6 {
                (
                    line.to_owned(),
                    " ".to_owned(),
                    String::new(),
                    String::new(),
                    String::new(),
                )
            } else {
                let ind = line.chars().nth(6).unwrap();
                if !is_indicator_char(ind) {
                    return Err(format!(
                        "Is {format} the correct line format (Columns 1-6 sequence number, column 7 indicator area, columns 8-72 for areas A and B)? Could not parse line {}: {line}",
                        line_number + 1
                    ));
                }
                (
                    char_slice(line, 0, Some(6)),
                    ind.to_string(),
                    char_slice(line, 7, Some(11)),
                    char_slice(line, 11, Some(72)),
                    char_slice(line, 72, None),
                )
            }
        }
        SourceFormat::Variable => {
            if char_len <= 6 {
                (
                    line.to_owned(),
                    " ".to_owned(),
                    String::new(),
                    String::new(),
                    String::new(),
                )
            } else {
                let ind = line.chars().nth(6).unwrap();
                if !is_indicator_char(ind) {
                    return Err(format!(
                        "Is {format} the correct line format (Columns 1-6 sequence number, column 7 indicator area, columns 8 and all following for areas A and B)? Could not parse line {}: {line}",
                        line_number + 1
                    ));
                }
                (
                    char_slice(line, 0, Some(6)),
                    ind.to_string(),
                    char_slice(line, 7, Some(11)),
                    char_slice(line, 11, None),
                    String::new(),
                )
            }
        }
        SourceFormat::Tandem => {
            if char_len == 0 {
                (
                    String::new(),
                    " ".to_owned(),
                    String::new(),
                    String::new(),
                    String::new(),
                )
            } else {
                let ind = line.chars().next().unwrap();
                if !is_indicator_char(ind) {
                    return Err(format!(
                        "Is {format} the correct line format (Column 1 indicator area, columns 2 and all following for areas A and B)? Could not parse line {}: {line}",
                        line_number + 1
                    ));
                }
                (
                    String::new(),
                    ind.to_string(),
                    char_slice(line, 1, Some(5)),
                    char_slice(line, 5, None),
                    String::new(),
                )
            }
        }
    };

    let line_type = determine_type(&indicator_area);
    Ok(CobolLine {
        sequence_area,
        indicator_area,
        content_area_a_original: content_area_a.clone(),
        content_area_b_original: content_area_b.clone(),
        content_area_a,
        content_area_b,
        comment_area,
        format,
        number: line_number,
        line_type,
    })
}

/// Split source text on CRLF or LF and parse every line.
pub fn read_lines(input: &str, format: SourceFormat) -> Result<Vec<CobolLine>, String> {
    if input.is_empty() {
        return Ok(Vec::new());
    }
    let mut result = Vec::new();
    let bytes = input.as_bytes();
    let mut start = 0;
    let mut i = 0;
    let mut line_number = 0;
    while i < bytes.len() {
        if bytes[i] == b'\r' {
            let line = &input[start..i];
            if i + 1 < bytes.len() && bytes[i + 1] == b'\n' {
                i += 1;
            }
            start = i + 1;
            result.push(parse_line(line, line_number, format)?);
            line_number += 1;
        } else if bytes[i] == b'\n' {
            let line = &input[start..i];
            start = i + 1;
            result.push(parse_line(line, line_number, format)?);
            line_number += 1;
        }
        i += 1;
    }
    if start < bytes.len() {
        result.push(parse_line(&input[start..], line_number, format)?);
    }
    Ok(result)
}
