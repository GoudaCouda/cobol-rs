// Generated from build/proleap-grammars/src/main/antlr4/io/proleap/cobol/CobolPreprocessor.g4 by ANTLR 4.13.2

use super::cobolpreprocessorparser::*;
use antlr4rust::tree::ParseTreeListener;

// A complete Visitor for a parse tree produced by CobolPreprocessorParser.

pub trait CobolPreprocessorBaseListener<'input>:
    ParseTreeListener<'input, CobolPreprocessorParserContextType> {

    /**
     * Enter a parse tree produced by \{@link CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_startrule(&mut self, _ctx: &StartRuleContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_startrule(&mut self, _ctx: &StartRuleContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_compileroptions(&mut self, _ctx: &CompilerOptionsContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_compileroptions(&mut self, _ctx: &CompilerOptionsContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_compilerxopts(&mut self, _ctx: &CompilerXOptsContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_compilerxopts(&mut self, _ctx: &CompilerXOptsContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_compileroption(&mut self, _ctx: &CompilerOptionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_compileroption(&mut self, _ctx: &CompilerOptionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_execcicsstatement(&mut self, _ctx: &ExecCicsStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_execcicsstatement(&mut self, _ctx: &ExecCicsStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_execsqlstatement(&mut self, _ctx: &ExecSqlStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_execsqlstatement(&mut self, _ctx: &ExecSqlStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_execsqlimsstatement(&mut self, _ctx: &ExecSqlImsStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_execsqlimsstatement(&mut self, _ctx: &ExecSqlImsStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_copystatement(&mut self, _ctx: &CopyStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_copystatement(&mut self, _ctx: &CopyStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_copysource(&mut self, _ctx: &CopySourceContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_copysource(&mut self, _ctx: &CopySourceContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_copylibrary(&mut self, _ctx: &CopyLibraryContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_copylibrary(&mut self, _ctx: &CopyLibraryContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_replacingphrase(&mut self, _ctx: &ReplacingPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_replacingphrase(&mut self, _ctx: &ReplacingPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_replacearea(&mut self, _ctx: &ReplaceAreaContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_replacearea(&mut self, _ctx: &ReplaceAreaContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_replacebystatement(&mut self, _ctx: &ReplaceByStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_replacebystatement(&mut self, _ctx: &ReplaceByStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_replaceoffstatement(&mut self, _ctx: &ReplaceOffStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_replaceoffstatement(&mut self, _ctx: &ReplaceOffStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_replaceclause(&mut self, _ctx: &ReplaceClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_replaceclause(&mut self, _ctx: &ReplaceClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_directoryphrase(&mut self, _ctx: &DirectoryPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_directoryphrase(&mut self, _ctx: &DirectoryPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_familyphrase(&mut self, _ctx: &FamilyPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_familyphrase(&mut self, _ctx: &FamilyPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_replaceable(&mut self, _ctx: &ReplaceableContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_replaceable(&mut self, _ctx: &ReplaceableContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_replacement(&mut self, _ctx: &ReplacementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_replacement(&mut self, _ctx: &ReplacementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_ejectstatement(&mut self, _ctx: &EjectStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_ejectstatement(&mut self, _ctx: &EjectStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_skipstatement(&mut self, _ctx: &SkipStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_skipstatement(&mut self, _ctx: &SkipStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_titlestatement(&mut self, _ctx: &TitleStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_titlestatement(&mut self, _ctx: &TitleStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_pseudotext(&mut self, _ctx: &PseudoTextContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_pseudotext(&mut self, _ctx: &PseudoTextContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_chardata(&mut self, _ctx: &CharDataContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_chardata(&mut self, _ctx: &CharDataContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_chardatasql(&mut self, _ctx: &CharDataSqlContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_chardatasql(&mut self, _ctx: &CharDataSqlContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_chardataline(&mut self, _ctx: &CharDataLineContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_chardataline(&mut self, _ctx: &CharDataLineContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_cobolword(&mut self, _ctx: &CobolWordContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_cobolword(&mut self, _ctx: &CobolWordContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_literal(&mut self, _ctx: &LiteralContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_literal(&mut self, _ctx: &LiteralContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_filename(&mut self, _ctx: &FilenameContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_filename(&mut self, _ctx: &FilenameContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_chardatakeyword(&mut self, _ctx: &CharDataKeywordContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolPreprocessorBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_chardatakeyword(&mut self, _ctx: &CharDataKeywordContext<'input>) {}


}