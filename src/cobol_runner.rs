use crate::grammar::{
    cobollexer::CobolLexer,
    cobolparser::{CobolParser, StartRuleContextAll},
};
use antlr4rust::{
    common_token_stream::CommonTokenStream,
    error_listener::ErrorListener,
    error_strategy::{BailErrorStrategy, DefaultErrorStrategy, ErrorStrategy},
    errors::ANTLRError,
    input_stream::InputStream,
    parser::{Parser, ParserNodeType},
    recognizer::Recognizer,
    token_factory::TokenFactory,
    PredictionMode,
};
use std::{cell::RefCell, rc::Rc};

/// Wraps `DefaultErrorStrategy` while disabling `sync()` lookahead checks.
/// In `antlr4rust` 0.6.0, `DefaultErrorStrategy::sync` does not include caller
/// `FOLLOW` tokens across `RULE_STOP` on `*`/`+` loops, causing false syntax
/// errors on valid periodless COBOL statements (e.g. `DISPLAY` or `MOVE` inside
/// `IF ... END-IF`). Real syntax errors are still caught by `match_token` /
/// `adaptive_predict` via `recover` and `recover_inline`.
struct NoSyncErrorStrategy<'a, Ctx: ParserNodeType<'a>>(DefaultErrorStrategy<'a, Ctx>);

antlr4rust::tid! { impl<'a, Ctx> TidAble<'a> for NoSyncErrorStrategy<'a, Ctx> where Ctx: ParserNodeType<'a> }

impl<'a, Ctx: ParserNodeType<'a>> NoSyncErrorStrategy<'a, Ctx> {
    fn new() -> Self {
        Self(DefaultErrorStrategy::new())
    }
}

impl<'a, Ctx, T> ErrorStrategy<'a, T> for NoSyncErrorStrategy<'a, Ctx>
where
    Ctx: ParserNodeType<'a>,
    T: Parser<'a, Node = Ctx>,
{
    fn reset(&mut self, recognizer: &mut T) {
        self.0.reset(recognizer);
    }

    fn recover_inline(
        &mut self,
        recognizer: &mut T,
    ) -> Result<<T::TF as TokenFactory<'a>>::Tok, ANTLRError> {
        self.0.recover_inline(recognizer)
    }

    fn recover(&mut self, recognizer: &mut T, e: &ANTLRError) -> Result<(), ANTLRError> {
        self.0.recover(recognizer, e)
    }

    fn sync(&mut self, _recognizer: &mut T) -> Result<(), ANTLRError> {
        Ok(())
    }

    fn in_error_recovery_mode(&mut self, recognizer: &mut T) -> bool {
        self.0.in_error_recovery_mode(recognizer)
    }

    fn report_error(&mut self, recognizer: &mut T, e: &ANTLRError) {
        self.0.report_error(recognizer, e);
    }

    fn report_match(&mut self, recognizer: &mut T) {
        self.0.report_match(recognizer);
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
                Box::new(NoSyncErrorStrategy::new()),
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

#[cfg(test)]
mod tests {
    use super::parse_cobol;
    use crate::preprocessor::{preprocess_str, PreprocessParams};
    use crate::SourceFormat;

    #[test]
    fn strict_rejects_syntax_error_while_tolerant_recovers() {
        let bad_cobol = r#"       IDENTIFICATION DIVISION.
       PROGRAM-ID. BADSYN.
       PROCEDURE DIVISION.
       MAIN-PARA.
           MOVE TO WS-X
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
        let (code, _) =
            preprocess_str(bad_cobol, "BADSYN.cbl", &params, &mut active).expect("preprocess_str");

        let strict_err = parse_cobol(&code, false).unwrap_err();
        assert!(strict_err.starts_with("COBOL syntax error: line "));

        let tolerant = parse_cobol(&code, true);
        assert!(tolerant.is_ok());
    }

    #[test]
    fn parses_periodless_multi_statement_blocks_strictly() {
        let cobol = r#"       IDENTIFICATION DIVISION.
       PROGRAM-ID. T2010TF.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  INST-AREA-PE-MU.
           03  INST-PAYMENT-DUE-DATE OCCURS 72 TIMES
                                           PIC 9(07) VALUE ZEROES.
       01  HOLD-EP-APPLIED-DATE            PIC 9(08) VALUE ZEROES.
       01  EPDIST-TS-FOR-DP-PAYMENT-NO     PIC X(04) VALUE SPACES.
       01  JCL-SOURCE-CODE                 PIC X(02) VALUE 'TF'.
       01  WS-TEST-PMT-NUM                 PIC 9(04) VALUE 5.
       01  HOLD-PAYMENT-NO                 PIC 9(04) VALUE ZEROES.
       PROCEDURE DIVISION.
       MAIN-PARA.
           DISPLAY "A"
           MOVE 1 TO WS-TEST-PMT-NUM
           ADD 1 TO WS-TEST-PMT-NUM
           MOVE 2 TO HOLD-PAYMENT-NO.
       TEST-TF-SELECTION.
           IF JCL-SOURCE-CODE = 'TF' AND
              EPDIST-TS-FOR-DP-PAYMENT-NO IS NUMERIC AND
              WS-TEST-PMT-NUM >= 1 AND
              WS-TEST-PMT-NUM <= 71 AND
              INST-PAYMENT-DUE-DATE(WS-TEST-PMT-NUM) > ZEROES
               DISPLAY '   USE FILE PAYMENT NUMBER'
               MOVE WS-TEST-PMT-NUM TO HOLD-PAYMENT-NO
           ELSE
               IF JCL-SOURCE-CODE = 'TF' AND
                  EPDIST-TS-FOR-DP-PAYMENT-NO NOT = SPACES AND
                  EPDIST-TS-FOR-DP-PAYMENT-NO NOT = '0000'
                   DISPLAY '   WARN: INVALID TF PMT NO '
                            EPDIST-TS-FOR-DP-PAYMENT-NO
                            ' - FALLING BACK TO 2010'
               END-IF
               PERFORM TEST-TF-SELECTION
               DISPLAY '   PAYMENT NUMBER TO USE ' HOLD-PAYMENT-NO
           END-IF.
           STOP RUN.
"#;
        let params = PreprocessParams {
            format: SourceFormat::Fixed,
            directories: &[],
            extensions: &[],
            ignore_syntax_errors: false,
            resolver: None,
        };
        let mut active = Vec::new();
        let (code, _) =
            preprocess_str(cobol, "T2010TF.cbl", &params, &mut active).expect("preprocess_str");
        parse_cobol(&code, false).expect("strict parse should succeed on periodless statements");
    }
}
