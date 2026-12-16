use super::{source_map::SourceMap, PreprocessParams};
use crate::grammar::{
    cobolpreprocessorlexer::CobolPreprocessorLexer,
    cobolpreprocessorlistener::CobolPreprocessorListener,
    cobolpreprocessorparser::{
        CobolPreprocessorParser, CobolPreprocessorParserContextType, CompilerOptionsContext,
        CopySourceContext, CopySourceContextAttrs, CopyStatementContext,
        CopyStatementContextAttrs, EjectStatementContext, ExecCicsStatementContext,
        ExecSqlImsStatementContext, ExecSqlStatementContext, LocalTokenFactory,
        ReplaceAreaContext, ReplaceAreaContextAttrs, ReplaceByStatementContext,
        ReplaceByStatementContextAttrs, ReplaceClauseContext, ReplaceClauseContextAttrs,
        ReplaceOffStatementContext, ReplaceableContext, ReplaceableContextAttrs,
        ReplacementContext, ReplacementContextAttrs, ReplacingPhraseContextAttrs,
        SkipStatementContext, StartRuleContext, TitleStatementContext,
    },
};
use antlr4rust::{
    common_token_stream::CommonTokenStream,
    error_listener::ErrorListener,
    error_strategy::{BailErrorStrategy, DefaultErrorStrategy},
    input_stream::InputStream,
    parser::Parser,
    parser_rule_context::ParserRuleContext,
    recognizer::Recognizer,
    token::{Token, TOKEN_EOF, TOKEN_HIDDEN_CHANNEL},
    token_factory::TokenFactory,
    token_stream::TokenStream,
    tree::{ParseTree, ParseTreeListener, ParseTreeWalker, TerminalNode},
    PredictionMode,
};
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    rc::Rc,
};
#[cfg(not(target_arch = "wasm32"))]
use std::fs;

const TRIGGERS: [&str; 12] = [
    "cbl",
    "copy",
    "exec sql",
    "exec sqlims",
    "exec cics",
    "process",
    "replace",
    "eject",
    "skip1",
    "skip2",
    "skip3",
    "title",
];

#[cfg(not(target_arch = "wasm32"))]
const BUILTIN_SQL_INCLUDES: [&str; 2] = ["SQLCA", "SQLDA"];
#[cfg(not(target_arch = "wasm32"))]
const DEFAULT_SQL_INCLUDE_EXTS: [&str; 13] = [
    "", "cpy", "CPY", "dcl", "DCL", "dclgen", "DCLGEN", "sql", "SQL", "inc", "INC", "cbl", "cob",
];

#[derive(Clone, Debug)]
struct TokenInfo {
    channel: isize,
    text: String,
}

#[derive(Clone, Debug)]
struct ReplacementMapping {
    sort_len: usize,
    replaceable: Option<String>,
    replacement: Option<String>,
}

impl ReplacementMapping {
    fn from_clause<'input>(
        clause: &ReplaceClauseContext<'input>,
        tokens: &[TokenInfo],
    ) -> Self {
        let replaceable_ctx = clause.replaceable();
        let replacement_ctx = clause.replacement();
        let sort_len = replaceable_ctx
            .as_ref()
            .map_or(0, |ctx| ctx.get_text().len());
        let replaceable = replaceable_ctx
            .as_deref()
            .and_then(|ctx| replaceable_text(ctx, tokens));
        let replacement = replacement_ctx
            .as_deref()
            .and_then(|ctx| replacement_text(ctx, tokens));
        Self {
            sort_len,
            replaceable,
            replacement,
        }
    }

    fn apply(&self, input: &str) -> String {
        let (Some(from), Some(to)) = (&self.replaceable, &self.replacement) else {
            return input.to_owned();
        };
        let parts: Vec<&str> = from.split_whitespace().collect();
        if parts.is_empty() {
            return input.to_owned();
        }
        replace_whitespace_separated(input, &parts, to)
    }
}

/// Replace occurrences of `parts` separated by arbitrary ASCII whitespace (`[\r\n\s]+`),
/// matching `CobolReplacementMapping.replace`.
fn replace_whitespace_separated(input: &str, parts: &[&str], replacement: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    let first = parts[0];
    while i < input.len() {
        if input[i..].starts_with(first) {
            let mut cursor = i + first.len();
            let mut matched = true;
            for part in &parts[1..] {
                let ws_start = cursor;
                while cursor < input.len()
                    && input.as_bytes()[cursor].is_ascii_whitespace()
                {
                    cursor += 1;
                }
                if cursor == ws_start || !input[cursor..].starts_with(part) {
                    matched = false;
                    break;
                }
                cursor += part.len();
            }
            if matched {
                out.push_str(replacement);
                i = cursor;
                continue;
            }
        }
        let ch = input[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn extract_pseudo_text(raw: &str) -> String {
    let trimmed = raw.trim();
    let stripped = trimmed
        .strip_prefix("==")
        .unwrap_or(trimmed);
    let stripped = stripped
        .strip_suffix("==")
        .unwrap_or(stripped);
    stripped.trim().to_owned()
}

fn replaceable_text<'input>(
    ctx: &ReplaceableContext<'input>,
    tokens: &[TokenInfo],
) -> Option<String> {
    if let Some(pseudo) = ctx.pseudoText() {
        let raw = text_including_hidden_tokens(&*pseudo, tokens);
        Some(extract_pseudo_text(&raw))
    } else if ctx.charDataLine().is_some() {
        Some(text_including_hidden_tokens(ctx, tokens))
    } else if ctx.cobolWord().is_some() {
        Some(ctx.get_text())
    } else { ctx.literal().map(|lit| lit.get_text()) }
}

fn replacement_text<'input>(
    ctx: &ReplacementContext<'input>,
    tokens: &[TokenInfo],
) -> Option<String> {
    if let Some(pseudo) = ctx.pseudoText() {
        let raw = text_including_hidden_tokens(&*pseudo, tokens);
        Some(extract_pseudo_text(&raw))
    } else if ctx.charDataLine().is_some() {
        Some(text_including_hidden_tokens(ctx, tokens))
    } else if ctx.cobolWord().is_some() {
        Some(ctx.get_text())
    } else { ctx.literal().map(|lit| lit.get_text()) }
}

#[derive(Default)]
struct DocumentContext {
    mappings: Vec<ReplacementMapping>,
    output: String,
    line_count: usize,
}

impl DocumentContext {
    fn new() -> Self {
        Self {
            mappings: Vec::new(),
            output: String::new(),
            line_count: 1,
        }
    }

    fn write(&mut self, text: &str) {
        if !text.is_empty() {
            self.output.push_str(text);
            self.line_count += text.bytes().filter(|&b| b == b'\n').count();
        }
    }

    fn apply_replacements(&mut self) {
        if self.mappings.is_empty() {
            return;
        }
        self.mappings.sort_by(|a, b| b.sort_len.cmp(&a.sort_len));
        for mapping in &self.mappings {
            self.output = mapping.apply(&self.output);
        }
        self.line_count = 1 + self.output.bytes().filter(|&b| b == b'\n').count();
    }
}

struct ErrorCollector(Rc<RefCell<Vec<String>>>);

impl<'a, T: Recognizer<'a>> ErrorListener<'a, T> for ErrorCollector {
    fn syntax_error(
        &self,
        _recognizer: &T,
        _offending_symbol: Option<&<T::TF as TokenFactory<'a>>::Inner>,
        line: isize,
        column: isize,
        msg: &str,
        _error: Option<&antlr4rust::errors::ANTLRError>,
    ) {
        self.0
            .borrow_mut()
            .push(format!("line {line}:{column} {msg}"));
    }
}

pub fn process_lines_with_source_map(
    code: &str,
    params: &PreprocessParams<'_>,
    source_file_name: &str,
    line_map: &[usize],
    active_files: &mut Vec<PathBuf>,
) -> Result<(String, SourceMap), String> {
    let mut source_map = SourceMap::new(source_file_name);
    let lower = code.to_ascii_lowercase();
    let requires_parser = TRIGGERS.iter().any(|t| lower.contains(t));
    if !requires_parser {
        let lines = 1 + code.bytes().filter(|&b| b == b'\n').count();
        source_map.add_code_segments(1, lines, 1, lines, source_file_name, line_map);
        return Ok((code.to_owned(), source_map));
    }

    let errors = Rc::new(RefCell::new(Vec::new()));
    let mut lexer = CobolPreprocessorLexer::new(InputStream::new(code));
    if !params.ignore_syntax_errors {
        lexer.remove_error_listeners();
        lexer.add_error_listener(Box::new(ErrorCollector(Rc::clone(&errors))));
    }
    let mut parser = CobolPreprocessorParser::with_strategy(
        CommonTokenStream::new(lexer),
        Box::new(BailErrorStrategy::new()),
    );
    parser
        .get_interpreter()
        .set_prediction_mode(PredictionMode::SLL);
    parser.remove_error_listeners();

    let tree = match parser.startRule() {
        Ok(tree) => tree,
        Err(_) => {
            errors.borrow_mut().clear();
            let mut lexer = CobolPreprocessorLexer::new(InputStream::new(code));
            if !params.ignore_syntax_errors {
                lexer.remove_error_listeners();
                lexer.add_error_listener(Box::new(ErrorCollector(Rc::clone(&errors))));
            }
            let mut parser = CobolPreprocessorParser::with_strategy(
                CommonTokenStream::new(lexer),
                Box::new(DefaultErrorStrategy::new()),
            );
            parser
                .get_interpreter()
                .set_prediction_mode(PredictionMode::LL);
            parser.remove_error_listeners();
            if !params.ignore_syntax_errors {
                parser.add_error_listener(Box::new(ErrorCollector(Rc::clone(&errors))));
            }
            parser
                .startRule()
                .map_err(|err| format!("preprocessor syntax error: {err:?}"))?
        }
    };

    if !params.ignore_syntax_errors {
        let recorded = RefCell::borrow(&errors);
        if let Some(first) = recorded.first() {
            return Err(format!("preprocessor syntax error: {first}"));
        }
    }

    let tokens = snapshot_tokens(parser.get_input_stream());
    let listener = Box::new(DocumentListener::new(
        params,
        tokens,
        source_file_name,
        source_map,
        line_map,
        active_files,
    ));
    let walked = ParseTreeWalker::<
        CobolPreprocessorParserContextType,
        dyn CobolPreprocessorListener<'_>,
    >::walk(listener, &*tree)
    .map_err(|err| format!("preprocessor walk error: {err:?}"))?;
    if let Some(err) = walked.error {
        return Err(err);
    }
    let output = walked
        .contexts
        .into_iter()
        .next()
        .map(|ctx| ctx.output)
        .unwrap_or_default();
    Ok((output, walked.source_map))
}

fn snapshot_tokens<'input>(
    stream: &dyn TokenStream<'input, TF = LocalTokenFactory<'input>>,
) -> Vec<TokenInfo> {
    let size = stream.size();
    let mut out = Vec::with_capacity(size.max(0) as usize);
    for i in 0..size {
        let tok = stream.get(i);
        out.push(TokenInfo {
            channel: tok.get_channel() as isize,
            text: tok.get_text().to_owned(),
        });
    }
    out
}

fn hidden_tokens_to_left(tok_pos: isize, tokens: &[TokenInfo]) -> String {
    if tok_pos <= 0 || tokens.is_empty() {
        return String::new();
    }
    let end = (tok_pos as usize).min(tokens.len());
    let mut start = end;
    while start > 0 {
        let prev = &tokens[start - 1];
        if prev.channel == 0 {
            break;
        }
        start -= 1;
    }
    let mut out = String::new();
    for tok in &tokens[start..end] {
        if tok.channel == TOKEN_HIDDEN_CHANNEL as isize {
            out.push_str(&tok.text);
        }
    }
    out
}

fn text_including_hidden_tokens<'input, T>(node: &T, tokens: &[TokenInfo]) -> String
where
    T: ParserRuleContext<'input> + ?Sized,
{
    let start = node.start().get_token_index();
    let stop = node.stop().get_token_index();
    if start < 0 || stop < start || tokens.is_empty() {
        return node.get_text();
    }
    let start_idx = start as usize;
    let stop_idx = (stop as usize).min(tokens.len().saturating_sub(1));
    if start_idx > stop_idx {
        return node.get_text();
    }
    let mut out = String::new();
    for tok in &tokens[start_idx..=stop_idx] {
        if tok.text != "<EOF>" {
            out.push_str(&tok.text);
        }
    }
    out
}

struct DocumentListener<'a> {
    params: &'a PreprocessParams<'a>,
    tokens: Vec<TokenInfo>,
    source_file_name: String,
    source_map: SourceMap,
    line_map: &'a [usize],
    active_files: &'a mut Vec<PathBuf>,
    contexts: Vec<DocumentContext>,
    prep_chunk_start: usize,
    orig_chunk_start: usize,
    error: Option<String>,
}

impl<'a> DocumentListener<'a> {
    fn new(
        params: &'a PreprocessParams<'a>,
        tokens: Vec<TokenInfo>,
        source_file_name: &str,
        mut source_map: SourceMap,
        line_map: &'a [usize],
        active_files: &'a mut Vec<PathBuf>,
    ) -> Self {
        source_map.primary_source_file = source_file_name.to_owned();
        Self {
            params,
            tokens,
            source_file_name: source_file_name.to_owned(),
            source_map,
            line_map,
            active_files,
            contexts: vec![DocumentContext::new()],
            prep_chunk_start: 1,
            orig_chunk_start: 1,
            error: None,
        }
    }

    fn ctx_mut(&mut self) -> &mut DocumentContext {
        self.contexts.last_mut().expect("document context stack")
    }

    fn push(&mut self) {
        self.contexts.push(DocumentContext::new());
    }

    fn pop(&mut self) -> DocumentContext {
        self.contexts.pop().expect("document context stack")
    }

    fn build_exec_lines(&self, text: &str, line_prefix: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let mut first = true;
        for line in text.lines() {
            if !first {
                out.push('\n');
            }
            let trimmed = line.trim();
            let prefixed = format!("{line_prefix} {trimmed}");
            let suffixed = suffix_end_exec(&prefixed);
            out.push_str(&suffixed);
            first = false;
        }
        out
    }

    fn include_resolved(
        &mut self,
        cb: &super::ResolvedCopybook,
        kind: &str,
        orig_line: usize,
    ) -> Result<(String, SourceMap), String> {
        if self.active_files.contains(&cb.key) {
            let name = Path::new(&cb.source_name)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or(&cb.source_name);
            return Err(format!(
                "{}:{}: cyclic {kind} {name}",
                self.source_file_name, orig_line
            ));
        }
        self.active_files.push(cb.key.clone());
        let result =
            super::preprocess_str(&cb.content, &cb.source_name, self.params, self.active_files);
        self.active_files.pop();
        result
    }

    #[cfg(target_arch = "wasm32")]
    fn include_file(
        &mut self,
        path: &Path,
        _kind: &str,
        orig_line: usize,
    ) -> Result<(String, SourceMap), String> {
        Err(format!(
            "{}:{}: copybook {} not found",
            self.source_file_name,
            orig_line,
            path.display()
        ))
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn include_file(
        &mut self,
        path: &Path,
        kind: &str,
        orig_line: usize,
    ) -> Result<(String, SourceMap), String> {
        let canonical = fs::canonicalize(path)
            .map_err(|err| format!("{}: {err}", path.display()))?;
        if self.active_files.contains(&canonical) {
            let name = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or_default();
            return Err(format!(
                "{}:{}: cyclic {kind} {name}",
                self.source_file_name, orig_line
            ));
        }
        self.active_files.push(canonical);
        let result = super::preprocess_file_with_active(path, self.params, self.active_files);
        self.active_files.pop();
        result
    }

    fn emit_included_content(
        &mut self,
        content: &str,
        child_map: &SourceMap,
        include_path: &Path,
        directive_line: usize,
        orig_stop_line: usize,
    ) {
        if self.contexts.len() == 1 {
            let prep_child_start = self.ctx_mut().line_count;
            let child_lines = if content.is_empty() {
                0
            } else {
                1 + content.bytes().filter(|&b| b == b'\n').count()
            };
            let first_entry = self.source_map.entries.len();
            if !child_map.entries.is_empty() {
                self.source_map.splice_child(prep_child_start, child_map);
            } else if child_lines > 0 {
                let name = include_path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("");
                self.source_map.add_entry(
                    prep_child_start,
                    prep_child_start + child_lines - 1,
                    name,
                    1,
                    child_lines,
                );
            }
            for entry in &mut self.source_map.entries[first_entry..] {
                entry.include_line = Some(directive_line);
            }
            self.ctx_mut().write(content);
            self.prep_chunk_start = prep_child_start + child_lines;
            self.orig_chunk_start = orig_stop_line + 1;
        } else {
            self.ctx_mut().write(content);
        }
    }
}

fn suffix_end_exec(line: &str) -> String {
    let lower = line.to_ascii_lowercase();
    let mut out = String::with_capacity(line.len() + 4);
    let mut i = 0;
    while let Some(pos) = lower[i..].find("end-exec") {
        let abs = i + pos;
        out.push_str(&line[i..abs + 8]);
        out.push_str(" }");
        i = abs + 8;
    }
    out.push_str(&line[i..]);
    out
}

fn parse_exec_sql_include(text: &str) -> Option<&str> {
    let trimmed = text.trim();
    let trimmed = trimmed.strip_suffix('.').unwrap_or(trimmed).trim_end();
    let mut parts = trimmed.split_whitespace();
    let w1 = parts.next()?;
    let w2 = parts.next()?;
    let w3 = parts.next()?;
    let member = parts.next()?;
    let w5 = parts.next()?;
    if parts.next().is_some() {
        return None;
    }
    if w1.eq_ignore_ascii_case("EXEC")
        && w2.eq_ignore_ascii_case("SQL")
        && w3.eq_ignore_ascii_case("INCLUDE")
        && w5.eq_ignore_ascii_case("END-EXEC")
    {
        Some(member)
    } else {
        None
    }
}

fn extract_copy_source_name<'input>(copy_source: &CopySourceContext<'input>) -> String {
    if let Some(word) = copy_source.cobolWord() {
        word.get_text()
    } else if let Some(lit) = copy_source.literal() {
        let t = lit.get_text();
        t.trim_matches(|c| c == '"' || c == '\'').to_owned()
    } else if let Some(file) = copy_source.filename() {
        file.get_text()
    } else {
        copy_source.get_text()
    }
}

fn find_copy_book<'input>(
    copy_source: &CopySourceContext<'input>,
    params: &PreprocessParams<'_>,
) -> Result<PathBuf, String> {
    let raw = extract_copy_source_name(copy_source);
    resolve_copybook(&raw, params.directories, params.extensions)
}

#[cfg(target_arch = "wasm32")]
fn resolve_copybook(
    name: &str,
    _directories: &[PathBuf],
    _extensions: &[String],
) -> Result<PathBuf, String> {
    Err(format!("copybook {name} not found"))
}

#[cfg(not(target_arch = "wasm32"))]
fn resolve_copybook(
    name: &str,
    directories: &[PathBuf],
    extensions: &[String],
) -> Result<PathBuf, String> {
    let mut candidates = Vec::new();
    let mut seen_canonical = Vec::new();
    let mut record = |path: PathBuf| {
        let canon = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
        if !seen_canonical.contains(&canon) {
            seen_canonical.push(canon);
            candidates.push(path);
        }
    };
    for dir in directories {
        if extensions.is_empty() {
            if let Ok(entries) = fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_file()
                        && path
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .is_some_and(|stem| stem.eq_ignore_ascii_case(name))
                    {
                        record(path);
                    }
                }
            }
        } else {
            for ext in extensions {
                let ext = ext.trim_start_matches('.');
                let filename = if ext.is_empty() {
                    name.to_owned()
                } else {
                    format!("{name}.{ext}")
                };
                let candidate = dir.join(&filename);
                if candidate.is_file() {
                    record(candidate);
                }
            }
        }
    }
    if candidates.is_empty() {
        return Err(format!("copybook {name} not found"));
    }
    if candidates.len() > 1 {
        return Err(format!("ambiguous copybook {name}"));
    }
    Ok(candidates.remove(0))
}

#[cfg(target_arch = "wasm32")]
fn find_sql_include_file(
    _member: &str,
    _primary_source_file: &str,
    _params: &PreprocessParams<'_>,
) -> Option<PathBuf> {
    None
}

#[cfg(not(target_arch = "wasm32"))]
fn find_sql_include_file(
    member: &str,
    primary_source_file: &str,
    params: &PreprocessParams<'_>,
) -> Option<PathBuf> {
    let trimmed = member.trim().trim_matches(|c| c == '\'' || c == '"');
    if trimmed.is_empty()
        || BUILTIN_SQL_INCLUDES
            .iter()
            .any(|b| b.eq_ignore_ascii_case(trimmed))
    {
        return None;
    }
    let primary_basename = Path::new(primary_source_file)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    let mut exts: Vec<&str> = params
        .extensions
        .iter()
        .map(|e| e.trim_start_matches('.'))
        .collect();
    for ext in DEFAULT_SQL_INCLUDE_EXTS {
        if !exts.contains(&ext) {
            exts.push(ext);
        }
    }
    for dir in params.directories {
        if !dir.is_dir() {
            continue;
        }
        for ext in &exts {
            let candidate_name = if ext.is_empty() {
                trimmed.to_owned()
            } else {
                format!("{trimmed}.{ext}")
            };
            let candidate = dir.join(&candidate_name);
            if candidate.is_file()
                && candidate
                    .file_name()
                    .and_then(|s| s.to_str())
                    .is_none_or(|n| !n.eq_ignore_ascii_case(primary_basename))
            {
                return Some(candidate);
            }
        }
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_file() {
                    continue;
                }
                let Some(fname) = path.file_name().and_then(|s| s.to_str()) else {
                    continue;
                };
                if fname.eq_ignore_ascii_case(primary_basename) {
                    continue;
                }
                let stem = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or(fname);
                if fname.eq_ignore_ascii_case(trimmed) || stem.eq_ignore_ascii_case(trimmed) {
                    return Some(path);
                }
            }
        }
    }
    None
}

impl<'a, 'input> ParseTreeListener<'input, CobolPreprocessorParserContextType>
    for DocumentListener<'a>
{
    fn visit_terminal(&mut self, node: &TerminalNode<'input, CobolPreprocessorParserContextType>) {
        if self.error.is_some() {
            return;
        }
        let tok_pos = node.symbol.get_token_index();
        let hidden = hidden_tokens_to_left(tok_pos, &self.tokens);
        self.ctx_mut().write(&hidden);
        if node.symbol.get_token_type() != TOKEN_EOF {
            self.ctx_mut().write(&node.get_text());
        }
    }
}

impl<'a, 'input> CobolPreprocessorListener<'input> for DocumentListener<'a> {
    fn enter_compilerOptions(&mut self, _ctx: &CompilerOptionsContext<'input>) {
        self.push();
    }

    fn exit_compilerOptions(&mut self, _ctx: &CompilerOptionsContext<'input>) {
        self.pop();
    }

    fn enter_ejectStatement(&mut self, _ctx: &EjectStatementContext<'input>) {
        self.push();
    }

    fn exit_ejectStatement(&mut self, _ctx: &EjectStatementContext<'input>) {
        self.pop();
    }

    fn enter_skipStatement(&mut self, _ctx: &SkipStatementContext<'input>) {
        self.push();
    }

    fn exit_skipStatement(&mut self, _ctx: &SkipStatementContext<'input>) {
        self.pop();
    }

    fn enter_titleStatement(&mut self, _ctx: &TitleStatementContext<'input>) {
        self.push();
    }

    fn exit_titleStatement(&mut self, _ctx: &TitleStatementContext<'input>) {
        self.pop();
    }

    fn enter_replaceArea(&mut self, _ctx: &ReplaceAreaContext<'input>) {
        self.push();
    }

    fn exit_replaceArea(&mut self, ctx: &ReplaceAreaContext<'input>) {
        if let Some(replace_by) = ctx.replaceByStatement() {
            let mappings = replace_by
                .replaceClause_all()
                .into_iter()
                .map(|c| ReplacementMapping::from_clause(&c, &self.tokens))
                .collect();
            self.ctx_mut().mappings = mappings;
            self.ctx_mut().apply_replacements();
        }
        let content = self.pop().output;
        self.ctx_mut().write(&content);
    }

    fn enter_replaceByStatement(&mut self, _ctx: &ReplaceByStatementContext<'input>) {
        self.push();
    }

    fn exit_replaceByStatement(&mut self, _ctx: &ReplaceByStatementContext<'input>) {
        self.pop();
    }

    fn enter_replaceOffStatement(&mut self, _ctx: &ReplaceOffStatementContext<'input>) {
        self.push();
    }

    fn exit_replaceOffStatement(&mut self, _ctx: &ReplaceOffStatementContext<'input>) {
        self.pop();
    }

    fn enter_execCicsStatement(&mut self, _ctx: &ExecCicsStatementContext<'input>) {
        self.push();
    }

    fn exit_execCicsStatement(&mut self, ctx: &ExecCicsStatementContext<'input>) {
        self.pop();
        self.push();
        let text = text_including_hidden_tokens(ctx, &self.tokens);
        let prefix = format!("{}*>EXECCICS", self.params.format.blank_sequence_area());
        let lines = self.build_exec_lines(&text, &prefix);
        self.ctx_mut().write(&lines);
        let content = self.pop().output;
        self.ctx_mut().write(&content);
    }

    fn enter_execSqlImsStatement(&mut self, _ctx: &ExecSqlImsStatementContext<'input>) {
        self.push();
    }

    fn exit_execSqlImsStatement(&mut self, ctx: &ExecSqlImsStatementContext<'input>) {
        self.pop();
        self.push();
        let text = text_including_hidden_tokens(ctx, &self.tokens);
        let prefix = format!("{}*>EXECSQLIMS", self.params.format.blank_sequence_area());
        let lines = self.build_exec_lines(&text, &prefix);
        self.ctx_mut().write(&lines);
        let content = self.pop().output;
        self.ctx_mut().write(&content);
    }

    fn enter_execSqlStatement(&mut self, _ctx: &ExecSqlStatementContext<'input>) {
        self.push();
    }

    fn exit_execSqlStatement(&mut self, ctx: &ExecSqlStatementContext<'input>) {
        self.pop();
        if self.error.is_some() {
            return;
        }
        let text = text_including_hidden_tokens(ctx, &self.tokens);
        if let Some(member) = parse_exec_sql_include(&text) {
            let orig_line = ctx.start().get_line().max(1) as usize;
            let resolved_line = self
                .line_map
                .get(orig_line)
                .copied()
                .filter(|&v| v > 0)
                .unwrap_or(orig_line);
            let included = if let Some(resolver) = self.params.resolver {
                match resolver.resolve(member) {
                    Ok(Some(cb)) => Some(
                        self.include_resolved(&cb, "EXEC SQL INCLUDE", resolved_line)
                            .map(|(c, m)| (c, m, PathBuf::from(&cb.source_name))),
                    ),
                    Ok(None) => None,
                    Err(err) => Some(Err(format!(
                        "{}:{}: {err}",
                        self.source_file_name, resolved_line
                    ))),
                }
            } else {
                find_sql_include_file(member, &self.source_file_name, self.params).map(|path| {
                    self.include_file(&path, "EXEC SQL INCLUDE", resolved_line)
                        .map(|(c, m)| (c, m, path))
                })
            };
            if let Some(res) = included {
                match res {
                    Ok((include_content, child_map, include_path)) => {
                        if self.contexts.len() == 1 {
                            let prep_child_start = self.ctx_mut().line_count;
                            let orig_copy_start = ctx.start().get_line() as usize;
                            if prep_child_start > self.prep_chunk_start
                                && orig_copy_start >= self.orig_chunk_start
                            {
                                self.source_map.add_code_segments(
                                    self.prep_chunk_start,
                                    prep_child_start - 1,
                                    self.orig_chunk_start,
                                    orig_copy_start - 1,
                                    &self.source_file_name,
                                    self.line_map,
                                );
                            }
                        }
                        let orig_copy_stop = ctx.stop().get_line() as usize;
                        self.emit_included_content(
                            &include_content,
                            &child_map,
                            &include_path,
                            resolved_line,
                            orig_copy_stop,
                        );
                        return;
                    }
                    Err(err) => {
                        self.error = Some(err);
                        return;
                    }
                }
            }
        }
        self.push();
        let prefix = format!("{}*>EXECSQL", self.params.format.blank_sequence_area());
        let lines = self.build_exec_lines(&text, &prefix);
        self.ctx_mut().write(&lines);
        let content = self.pop().output;
        self.ctx_mut().write(&content);
    }

    fn enter_copyStatement(&mut self, ctx: &CopyStatementContext<'input>) {
        if self.contexts.len() == 1 {
            let prep_copy_start = self.ctx_mut().line_count;
            let orig_copy_start = ctx.start().get_line() as usize;
            if prep_copy_start > self.prep_chunk_start
                && orig_copy_start >= self.orig_chunk_start
            {
                self.source_map.add_code_segments(
                    self.prep_chunk_start,
                    prep_copy_start - 1,
                    self.orig_chunk_start,
                    orig_copy_start - 1,
                    &self.source_file_name,
                    self.line_map,
                );
            }
        }
        self.push();
    }

    fn exit_copyStatement(&mut self, ctx: &CopyStatementContext<'input>) {
        self.pop();
        if self.error.is_some() {
            return;
        }
        self.push();
        let mut mappings = Vec::new();
        for phrase in ctx.replacingPhrase_all() {
            for clause in phrase.replaceClause_all() {
                mappings.push(ReplacementMapping::from_clause(&clause, &self.tokens));
            }
        }
        self.ctx_mut().mappings = mappings;

        let orig_line = ctx.start().get_line().max(1) as usize;
        let resolved_line = self
            .line_map
            .get(orig_line)
            .copied()
            .filter(|&v| v > 0)
            .unwrap_or(orig_line);

        let copy_res = match ctx.copySource().as_deref() {
            Some(source) => {
                if let Some(resolver) = self.params.resolver {
                    let raw = extract_copy_source_name(source);
                    match resolver.resolve(&raw) {
                        Ok(Some(cb)) => self
                            .include_resolved(&cb, "COPY", resolved_line)
                            .map(|(c, m)| (c, m, PathBuf::from(&cb.source_name))),
                        Ok(None) => Err(format!(
                            "{}:{}: copybook {raw} not found",
                            self.source_file_name, resolved_line
                        )),
                        Err(err) => Err(format!(
                            "{}:{}: {err}",
                            self.source_file_name, resolved_line
                        )),
                    }
                } else {
                    match find_copy_book(source, self.params) {
                        Ok(path) => self
                            .include_file(&path, "COPY", resolved_line)
                            .map(|(c, m)| (c, m, path)),
                        Err(err) => Err(format!(
                            "{}:{}: {err}",
                            self.source_file_name, resolved_line
                        )),
                    }
                }
            }
            None => Err(format!(
                "{}:{}: missing COPY source",
                self.source_file_name, resolved_line
            )),
        };

        let (copy_content, child_map, copy_path) = match copy_res {
            Ok(res) => res,
            Err(err) => {
                self.error = Some(err);
                self.pop();
                return;
            }
        };

        self.ctx_mut().write(&copy_content);
        self.ctx_mut().apply_replacements();
        let content = self.pop().output;

        let orig_copy_stop = ctx.stop().get_line() as usize;
        self.emit_included_content(&content, &child_map, &copy_path, resolved_line, orig_copy_stop);
    }

    fn exit_startRule(&mut self, _ctx: &StartRuleContext<'input>) {
        if self.contexts.len() == 1 {
            let total_prep_lines = self.ctx_mut().line_count;
            if total_prep_lines >= self.prep_chunk_start {
                let count = total_prep_lines - self.prep_chunk_start;
                self.source_map.add_code_segments(
                    self.prep_chunk_start,
                    total_prep_lines,
                    self.orig_chunk_start,
                    self.orig_chunk_start + count,
                    &self.source_file_name,
                    self.line_map,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::preprocessor::{preprocess_str, PreprocessParams};
    use crate::SourceFormat;

    #[test]
    fn preprocess_handles_compiler_listing_replace_and_sqlca_directives() {
        let cobol = r#"       CBL LIST,MAP
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PREPDIR.
       EJECT
       SKIP1
       TITLE 'TEST LISTING'
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
       REPLACE ==:TAG:== BY ==WS-VALUE==.
       01 :TAG: PIC X(4) VALUE 'OK'.
       REPLACE OFF.
       01 WS-KEEP PIC X(4) VALUE 'NO'.
       PROCEDURE DIVISION.
       MAIN-PARA.
           DISPLAY WS-VALUE
           GOBACK.
"#;
        let params = PreprocessParams {
            format: SourceFormat::Fixed,
            directories: &[],
            extensions: &[],
            ignore_syntax_errors: false,
            resolver: None,
        };
        let mut active = Vec::new();
        let (code, _source_map) =
            preprocess_str(cobol, "PREPDIR.cbl", &params, &mut active).expect("preprocess_str");

        assert!(code.contains("01 WS-VALUE PIC X(4) VALUE 'OK'."));
        assert!(!code.contains(":TAG:"));
        assert!(code.contains("01 WS-KEEP PIC X(4) VALUE 'NO'."));
        assert!(code.contains("*>EXECSQL"));
        assert!(!code.contains("EJECT"));
        assert!(!code.contains("SKIP1"));
    }
}

