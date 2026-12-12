use crate::grammar::{
    cobollexer::CobolLexer,
    cobolparser::{CobolParser, StartRuleContextAll},
};
use antlr4rust::{
    common_token_stream::CommonTokenStream,
    error_listener::ErrorListener,
    error_strategy::{BailErrorStrategy, DefaultErrorStrategy},
    input_stream::InputStream,
    parser::Parser,
    recognizer::Recognizer,
    token_factory::TokenFactory,
    PredictionMode,
};
use std::{cell::RefCell, rc::Rc};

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

/// Parse preprocessed COBOL text using Java's two-stage SLL -> LL prediction path,
/// returning the retained ANTLR parse tree.
pub fn parse_cobol<'input>(
    code: &'input str,
    ignore_syntax_errors: bool,
) -> Result<Rc<StartRuleContextAll<'input>>, String> {
    let errors = Rc::new(RefCell::new(Vec::new()));

    // Stage 1: Fast SLL prediction mode with BailErrorStrategy.
    let mut lexer = CobolLexer::new(InputStream::new(code));
    if !ignore_syntax_errors {
        lexer.remove_error_listeners();
        lexer.add_error_listener(Box::new(ErrorCollector(Rc::clone(&errors))));
    }
    let mut parser = CobolParser::with_strategy(
        CommonTokenStream::new(lexer),
        Box::new(BailErrorStrategy::new()),
    );
    parser
        .get_interpreter()
        .set_prediction_mode(PredictionMode::SLL);
    parser.remove_error_listeners();

    let tree = match parser.startRule() {
        Ok(tree) if errors.borrow().is_empty() => tree,
        _ => {
            // Stage 2: Rewind / re-lex and fall back to full LL prediction.
            errors.borrow_mut().clear();
            let mut lexer = CobolLexer::new(InputStream::new(code));
            if !ignore_syntax_errors {
                lexer.remove_error_listeners();
                lexer.add_error_listener(Box::new(ErrorCollector(Rc::clone(&errors))));
            }
            let mut parser = CobolParser::with_strategy(
                CommonTokenStream::new(lexer),
                Box::new(DefaultErrorStrategy::new()),
            );
            parser
                .get_interpreter()
                .set_prediction_mode(PredictionMode::LL);
            parser.remove_error_listeners();
            if !ignore_syntax_errors {
                parser.add_error_listener(Box::new(ErrorCollector(Rc::clone(&errors))));
            }
            parser
                .startRule()
                .map_err(|err| format!("unsupported COBOL syntax: {err:?}"))?
        }
    };

    if !ignore_syntax_errors {
        let recorded = errors.borrow();
        if let Some(first) = recorded.first() {
            return Err(format!("COBOL syntax error: {first}"));
        }
    }

    Ok(tree)
}
