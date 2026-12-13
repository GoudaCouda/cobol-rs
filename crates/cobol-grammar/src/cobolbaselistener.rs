// Generated from build/migrate-to-rust/compatibility-audit/shipped/Cobol.g4 by ANTLR 4.13.2

use super::cobolparser::*;
use antlr4rust::tree::ParseTreeListener;

// A complete Visitor for a parse tree produced by CobolParser.

pub trait CobolBaseListener<'input>:
    ParseTreeListener<'input, CobolParserContextType> {

    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_startrule(&mut self, _ctx: &StartRuleContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_startrule(&mut self, _ctx: &StartRuleContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_compilationunit(&mut self, _ctx: &CompilationUnitContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_compilationunit(&mut self, _ctx: &CompilationUnitContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_programunit(&mut self, _ctx: &ProgramUnitContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_programunit(&mut self, _ctx: &ProgramUnitContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_endprogramstatement(&mut self, _ctx: &EndProgramStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_endprogramstatement(&mut self, _ctx: &EndProgramStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_identificationdivision(&mut self, _ctx: &IdentificationDivisionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_identificationdivision(&mut self, _ctx: &IdentificationDivisionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_identificationdivisionbody(&mut self, _ctx: &IdentificationDivisionBodyContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_identificationdivisionbody(&mut self, _ctx: &IdentificationDivisionBodyContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_programidparagraph(&mut self, _ctx: &ProgramIdParagraphContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_programidparagraph(&mut self, _ctx: &ProgramIdParagraphContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_authorparagraph(&mut self, _ctx: &AuthorParagraphContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_authorparagraph(&mut self, _ctx: &AuthorParagraphContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_installationparagraph(&mut self, _ctx: &InstallationParagraphContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_installationparagraph(&mut self, _ctx: &InstallationParagraphContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_datewrittenparagraph(&mut self, _ctx: &DateWrittenParagraphContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_datewrittenparagraph(&mut self, _ctx: &DateWrittenParagraphContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_datecompiledparagraph(&mut self, _ctx: &DateCompiledParagraphContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_datecompiledparagraph(&mut self, _ctx: &DateCompiledParagraphContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_securityparagraph(&mut self, _ctx: &SecurityParagraphContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_securityparagraph(&mut self, _ctx: &SecurityParagraphContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_remarksparagraph(&mut self, _ctx: &RemarksParagraphContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_remarksparagraph(&mut self, _ctx: &RemarksParagraphContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_environmentdivision(&mut self, _ctx: &EnvironmentDivisionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_environmentdivision(&mut self, _ctx: &EnvironmentDivisionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_environmentdivisionbody(&mut self, _ctx: &EnvironmentDivisionBodyContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_environmentdivisionbody(&mut self, _ctx: &EnvironmentDivisionBodyContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_configurationsection(&mut self, _ctx: &ConfigurationSectionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_configurationsection(&mut self, _ctx: &ConfigurationSectionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_configurationsectionparagraph(&mut self, _ctx: &ConfigurationSectionParagraphContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_configurationsectionparagraph(&mut self, _ctx: &ConfigurationSectionParagraphContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_sourcecomputerparagraph(&mut self, _ctx: &SourceComputerParagraphContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_sourcecomputerparagraph(&mut self, _ctx: &SourceComputerParagraphContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_objectcomputerparagraph(&mut self, _ctx: &ObjectComputerParagraphContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_objectcomputerparagraph(&mut self, _ctx: &ObjectComputerParagraphContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_objectcomputerclause(&mut self, _ctx: &ObjectComputerClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_objectcomputerclause(&mut self, _ctx: &ObjectComputerClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_memorysizeclause(&mut self, _ctx: &MemorySizeClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_memorysizeclause(&mut self, _ctx: &MemorySizeClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_disksizeclause(&mut self, _ctx: &DiskSizeClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_disksizeclause(&mut self, _ctx: &DiskSizeClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_collatingsequenceclause(&mut self, _ctx: &CollatingSequenceClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_collatingsequenceclause(&mut self, _ctx: &CollatingSequenceClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_collatingsequenceclausealphanumeric(&mut self, _ctx: &CollatingSequenceClauseAlphanumericContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_collatingsequenceclausealphanumeric(&mut self, _ctx: &CollatingSequenceClauseAlphanumericContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_collatingsequenceclausenational(&mut self, _ctx: &CollatingSequenceClauseNationalContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_collatingsequenceclausenational(&mut self, _ctx: &CollatingSequenceClauseNationalContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_segmentlimitclause(&mut self, _ctx: &SegmentLimitClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_segmentlimitclause(&mut self, _ctx: &SegmentLimitClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_charactersetclause(&mut self, _ctx: &CharacterSetClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_charactersetclause(&mut self, _ctx: &CharacterSetClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_specialnamesparagraph(&mut self, _ctx: &SpecialNamesParagraphContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_specialnamesparagraph(&mut self, _ctx: &SpecialNamesParagraphContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_specialnameclause(&mut self, _ctx: &SpecialNameClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_specialnameclause(&mut self, _ctx: &SpecialNameClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_alphabetclause(&mut self, _ctx: &AlphabetClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_alphabetclause(&mut self, _ctx: &AlphabetClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_alphabetclauseformat1(&mut self, _ctx: &AlphabetClauseFormat1Context<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_alphabetclauseformat1(&mut self, _ctx: &AlphabetClauseFormat1Context<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_alphabetliterals(&mut self, _ctx: &AlphabetLiteralsContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_alphabetliterals(&mut self, _ctx: &AlphabetLiteralsContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_alphabetthrough(&mut self, _ctx: &AlphabetThroughContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_alphabetthrough(&mut self, _ctx: &AlphabetThroughContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_alphabetalso(&mut self, _ctx: &AlphabetAlsoContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_alphabetalso(&mut self, _ctx: &AlphabetAlsoContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_alphabetclauseformat2(&mut self, _ctx: &AlphabetClauseFormat2Context<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_alphabetclauseformat2(&mut self, _ctx: &AlphabetClauseFormat2Context<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_channelclause(&mut self, _ctx: &ChannelClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_channelclause(&mut self, _ctx: &ChannelClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_classclause(&mut self, _ctx: &ClassClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_classclause(&mut self, _ctx: &ClassClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_classclausethrough(&mut self, _ctx: &ClassClauseThroughContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_classclausethrough(&mut self, _ctx: &ClassClauseThroughContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_classclausefrom(&mut self, _ctx: &ClassClauseFromContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_classclausefrom(&mut self, _ctx: &ClassClauseFromContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_classclauseto(&mut self, _ctx: &ClassClauseToContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_classclauseto(&mut self, _ctx: &ClassClauseToContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_currencysignclause(&mut self, _ctx: &CurrencySignClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_currencysignclause(&mut self, _ctx: &CurrencySignClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_decimalpointclause(&mut self, _ctx: &DecimalPointClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_decimalpointclause(&mut self, _ctx: &DecimalPointClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_defaultcomputationalsignclause(&mut self, _ctx: &DefaultComputationalSignClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_defaultcomputationalsignclause(&mut self, _ctx: &DefaultComputationalSignClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_defaultdisplaysignclause(&mut self, _ctx: &DefaultDisplaySignClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_defaultdisplaysignclause(&mut self, _ctx: &DefaultDisplaySignClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_environmentswitchnameclause(&mut self, _ctx: &EnvironmentSwitchNameClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_environmentswitchnameclause(&mut self, _ctx: &EnvironmentSwitchNameClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_environmentswitchnamespecialnamesstatusphrase(&mut self, _ctx: &EnvironmentSwitchNameSpecialNamesStatusPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_environmentswitchnamespecialnamesstatusphrase(&mut self, _ctx: &EnvironmentSwitchNameSpecialNamesStatusPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_odtclause(&mut self, _ctx: &OdtClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_odtclause(&mut self, _ctx: &OdtClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reservenetworkclause(&mut self, _ctx: &ReserveNetworkClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reservenetworkclause(&mut self, _ctx: &ReserveNetworkClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_symboliccharactersclause(&mut self, _ctx: &SymbolicCharactersClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_symboliccharactersclause(&mut self, _ctx: &SymbolicCharactersClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_symboliccharacters(&mut self, _ctx: &SymbolicCharactersContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_symboliccharacters(&mut self, _ctx: &SymbolicCharactersContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_inputoutputsection(&mut self, _ctx: &InputOutputSectionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_inputoutputsection(&mut self, _ctx: &InputOutputSectionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_inputoutputsectionparagraph(&mut self, _ctx: &InputOutputSectionParagraphContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_inputoutputsectionparagraph(&mut self, _ctx: &InputOutputSectionParagraphContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_filecontrolparagraph(&mut self, _ctx: &FileControlParagraphContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_filecontrolparagraph(&mut self, _ctx: &FileControlParagraphContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_filecontrolentry(&mut self, _ctx: &FileControlEntryContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_filecontrolentry(&mut self, _ctx: &FileControlEntryContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_selectclause(&mut self, _ctx: &SelectClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_selectclause(&mut self, _ctx: &SelectClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_filecontrolclause(&mut self, _ctx: &FileControlClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_filecontrolclause(&mut self, _ctx: &FileControlClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_assignclause(&mut self, _ctx: &AssignClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_assignclause(&mut self, _ctx: &AssignClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reserveclause(&mut self, _ctx: &ReserveClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reserveclause(&mut self, _ctx: &ReserveClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_organizationclause(&mut self, _ctx: &OrganizationClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_organizationclause(&mut self, _ctx: &OrganizationClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_paddingcharacterclause(&mut self, _ctx: &PaddingCharacterClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_paddingcharacterclause(&mut self, _ctx: &PaddingCharacterClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_recorddelimiterclause(&mut self, _ctx: &RecordDelimiterClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_recorddelimiterclause(&mut self, _ctx: &RecordDelimiterClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_accessmodeclause(&mut self, _ctx: &AccessModeClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_accessmodeclause(&mut self, _ctx: &AccessModeClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_recordkeyclause(&mut self, _ctx: &RecordKeyClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_recordkeyclause(&mut self, _ctx: &RecordKeyClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_alternaterecordkeyclause(&mut self, _ctx: &AlternateRecordKeyClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_alternaterecordkeyclause(&mut self, _ctx: &AlternateRecordKeyClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_passwordclause(&mut self, _ctx: &PasswordClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_passwordclause(&mut self, _ctx: &PasswordClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_filestatusclause(&mut self, _ctx: &FileStatusClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_filestatusclause(&mut self, _ctx: &FileStatusClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_relativekeyclause(&mut self, _ctx: &RelativeKeyClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_relativekeyclause(&mut self, _ctx: &RelativeKeyClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_iocontrolparagraph(&mut self, _ctx: &IoControlParagraphContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_iocontrolparagraph(&mut self, _ctx: &IoControlParagraphContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_iocontrolclause(&mut self, _ctx: &IoControlClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_iocontrolclause(&mut self, _ctx: &IoControlClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_rerunclause(&mut self, _ctx: &RerunClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_rerunclause(&mut self, _ctx: &RerunClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reruneveryrecords(&mut self, _ctx: &RerunEveryRecordsContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reruneveryrecords(&mut self, _ctx: &RerunEveryRecordsContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reruneveryof(&mut self, _ctx: &RerunEveryOfContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reruneveryof(&mut self, _ctx: &RerunEveryOfContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reruneveryclock(&mut self, _ctx: &RerunEveryClockContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reruneveryclock(&mut self, _ctx: &RerunEveryClockContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_sameclause(&mut self, _ctx: &SameClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_sameclause(&mut self, _ctx: &SameClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_multiplefileclause(&mut self, _ctx: &MultipleFileClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_multiplefileclause(&mut self, _ctx: &MultipleFileClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_multiplefileposition(&mut self, _ctx: &MultipleFilePositionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_multiplefileposition(&mut self, _ctx: &MultipleFilePositionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_commitmentcontrolclause(&mut self, _ctx: &CommitmentControlClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_commitmentcontrolclause(&mut self, _ctx: &CommitmentControlClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_datadivision(&mut self, _ctx: &DataDivisionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_datadivision(&mut self, _ctx: &DataDivisionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_datadivisionsection(&mut self, _ctx: &DataDivisionSectionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_datadivisionsection(&mut self, _ctx: &DataDivisionSectionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_filesection(&mut self, _ctx: &FileSectionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_filesection(&mut self, _ctx: &FileSectionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_filedescriptionentry(&mut self, _ctx: &FileDescriptionEntryContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_filedescriptionentry(&mut self, _ctx: &FileDescriptionEntryContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_filedescriptionentryclause(&mut self, _ctx: &FileDescriptionEntryClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_filedescriptionentryclause(&mut self, _ctx: &FileDescriptionEntryClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_externalclause(&mut self, _ctx: &ExternalClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_externalclause(&mut self, _ctx: &ExternalClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_globalclause(&mut self, _ctx: &GlobalClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_globalclause(&mut self, _ctx: &GlobalClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_blockcontainsclause(&mut self, _ctx: &BlockContainsClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_blockcontainsclause(&mut self, _ctx: &BlockContainsClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_blockcontainsto(&mut self, _ctx: &BlockContainsToContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_blockcontainsto(&mut self, _ctx: &BlockContainsToContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_recordcontainsclause(&mut self, _ctx: &RecordContainsClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_recordcontainsclause(&mut self, _ctx: &RecordContainsClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_recordcontainsclauseformat1(&mut self, _ctx: &RecordContainsClauseFormat1Context<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_recordcontainsclauseformat1(&mut self, _ctx: &RecordContainsClauseFormat1Context<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_recordcontainsclauseformat2(&mut self, _ctx: &RecordContainsClauseFormat2Context<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_recordcontainsclauseformat2(&mut self, _ctx: &RecordContainsClauseFormat2Context<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_recordcontainsclauseformat3(&mut self, _ctx: &RecordContainsClauseFormat3Context<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_recordcontainsclauseformat3(&mut self, _ctx: &RecordContainsClauseFormat3Context<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_recordcontainsto(&mut self, _ctx: &RecordContainsToContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_recordcontainsto(&mut self, _ctx: &RecordContainsToContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_labelrecordsclause(&mut self, _ctx: &LabelRecordsClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_labelrecordsclause(&mut self, _ctx: &LabelRecordsClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_valueofclause(&mut self, _ctx: &ValueOfClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_valueofclause(&mut self, _ctx: &ValueOfClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_valuepair(&mut self, _ctx: &ValuePairContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_valuepair(&mut self, _ctx: &ValuePairContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_datarecordsclause(&mut self, _ctx: &DataRecordsClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_datarecordsclause(&mut self, _ctx: &DataRecordsClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_linageclause(&mut self, _ctx: &LinageClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_linageclause(&mut self, _ctx: &LinageClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_linageat(&mut self, _ctx: &LinageAtContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_linageat(&mut self, _ctx: &LinageAtContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_linagefootingat(&mut self, _ctx: &LinageFootingAtContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_linagefootingat(&mut self, _ctx: &LinageFootingAtContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_linagelinesattop(&mut self, _ctx: &LinageLinesAtTopContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_linagelinesattop(&mut self, _ctx: &LinageLinesAtTopContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_linagelinesatbottom(&mut self, _ctx: &LinageLinesAtBottomContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_linagelinesatbottom(&mut self, _ctx: &LinageLinesAtBottomContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_recordingmodeclause(&mut self, _ctx: &RecordingModeClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_recordingmodeclause(&mut self, _ctx: &RecordingModeClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_modestatement(&mut self, _ctx: &ModeStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_modestatement(&mut self, _ctx: &ModeStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_codesetclause(&mut self, _ctx: &CodeSetClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_codesetclause(&mut self, _ctx: &CodeSetClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportclause(&mut self, _ctx: &ReportClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportclause(&mut self, _ctx: &ReportClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_databasesection(&mut self, _ctx: &DataBaseSectionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_databasesection(&mut self, _ctx: &DataBaseSectionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_databasesectionentry(&mut self, _ctx: &DataBaseSectionEntryContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_databasesectionentry(&mut self, _ctx: &DataBaseSectionEntryContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_workingstoragesection(&mut self, _ctx: &WorkingStorageSectionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_workingstoragesection(&mut self, _ctx: &WorkingStorageSectionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_linkagesection(&mut self, _ctx: &LinkageSectionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_linkagesection(&mut self, _ctx: &LinkageSectionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_communicationsection(&mut self, _ctx: &CommunicationSectionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_communicationsection(&mut self, _ctx: &CommunicationSectionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_communicationdescriptionentry(&mut self, _ctx: &CommunicationDescriptionEntryContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_communicationdescriptionentry(&mut self, _ctx: &CommunicationDescriptionEntryContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_communicationdescriptionentryformat1(&mut self, _ctx: &CommunicationDescriptionEntryFormat1Context<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_communicationdescriptionentryformat1(&mut self, _ctx: &CommunicationDescriptionEntryFormat1Context<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_communicationdescriptionentryformat2(&mut self, _ctx: &CommunicationDescriptionEntryFormat2Context<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_communicationdescriptionentryformat2(&mut self, _ctx: &CommunicationDescriptionEntryFormat2Context<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_communicationdescriptionentryformat3(&mut self, _ctx: &CommunicationDescriptionEntryFormat3Context<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_communicationdescriptionentryformat3(&mut self, _ctx: &CommunicationDescriptionEntryFormat3Context<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_destinationcountclause(&mut self, _ctx: &DestinationCountClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_destinationcountclause(&mut self, _ctx: &DestinationCountClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_destinationtableclause(&mut self, _ctx: &DestinationTableClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_destinationtableclause(&mut self, _ctx: &DestinationTableClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_endkeyclause(&mut self, _ctx: &EndKeyClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_endkeyclause(&mut self, _ctx: &EndKeyClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_errorkeyclause(&mut self, _ctx: &ErrorKeyClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_errorkeyclause(&mut self, _ctx: &ErrorKeyClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_messagecountclause(&mut self, _ctx: &MessageCountClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_messagecountclause(&mut self, _ctx: &MessageCountClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_messagedateclause(&mut self, _ctx: &MessageDateClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_messagedateclause(&mut self, _ctx: &MessageDateClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_messagetimeclause(&mut self, _ctx: &MessageTimeClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_messagetimeclause(&mut self, _ctx: &MessageTimeClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_statuskeyclause(&mut self, _ctx: &StatusKeyClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_statuskeyclause(&mut self, _ctx: &StatusKeyClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_symbolicdestinationclause(&mut self, _ctx: &SymbolicDestinationClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_symbolicdestinationclause(&mut self, _ctx: &SymbolicDestinationClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_symbolicqueueclause(&mut self, _ctx: &SymbolicQueueClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_symbolicqueueclause(&mut self, _ctx: &SymbolicQueueClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_symbolicsourceclause(&mut self, _ctx: &SymbolicSourceClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_symbolicsourceclause(&mut self, _ctx: &SymbolicSourceClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_symbolicterminalclause(&mut self, _ctx: &SymbolicTerminalClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_symbolicterminalclause(&mut self, _ctx: &SymbolicTerminalClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_symbolicsubqueueclause(&mut self, _ctx: &SymbolicSubQueueClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_symbolicsubqueueclause(&mut self, _ctx: &SymbolicSubQueueClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_textlengthclause(&mut self, _ctx: &TextLengthClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_textlengthclause(&mut self, _ctx: &TextLengthClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_localstoragesection(&mut self, _ctx: &LocalStorageSectionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_localstoragesection(&mut self, _ctx: &LocalStorageSectionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screensection(&mut self, _ctx: &ScreenSectionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screensection(&mut self, _ctx: &ScreenSectionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screendescriptionentry(&mut self, _ctx: &ScreenDescriptionEntryContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screendescriptionentry(&mut self, _ctx: &ScreenDescriptionEntryContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screendescriptionblankclause(&mut self, _ctx: &ScreenDescriptionBlankClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screendescriptionblankclause(&mut self, _ctx: &ScreenDescriptionBlankClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screendescriptionbellclause(&mut self, _ctx: &ScreenDescriptionBellClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screendescriptionbellclause(&mut self, _ctx: &ScreenDescriptionBellClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screendescriptionblinkclause(&mut self, _ctx: &ScreenDescriptionBlinkClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screendescriptionblinkclause(&mut self, _ctx: &ScreenDescriptionBlinkClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screendescriptioneraseclause(&mut self, _ctx: &ScreenDescriptionEraseClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screendescriptioneraseclause(&mut self, _ctx: &ScreenDescriptionEraseClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screendescriptionlightclause(&mut self, _ctx: &ScreenDescriptionLightClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screendescriptionlightclause(&mut self, _ctx: &ScreenDescriptionLightClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screendescriptiongridclause(&mut self, _ctx: &ScreenDescriptionGridClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screendescriptiongridclause(&mut self, _ctx: &ScreenDescriptionGridClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screendescriptionreversevideoclause(&mut self, _ctx: &ScreenDescriptionReverseVideoClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screendescriptionreversevideoclause(&mut self, _ctx: &ScreenDescriptionReverseVideoClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screendescriptionunderlineclause(&mut self, _ctx: &ScreenDescriptionUnderlineClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screendescriptionunderlineclause(&mut self, _ctx: &ScreenDescriptionUnderlineClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screendescriptionsizeclause(&mut self, _ctx: &ScreenDescriptionSizeClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screendescriptionsizeclause(&mut self, _ctx: &ScreenDescriptionSizeClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screendescriptionlineclause(&mut self, _ctx: &ScreenDescriptionLineClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screendescriptionlineclause(&mut self, _ctx: &ScreenDescriptionLineClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screendescriptioncolumnclause(&mut self, _ctx: &ScreenDescriptionColumnClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screendescriptioncolumnclause(&mut self, _ctx: &ScreenDescriptionColumnClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screendescriptionforegroundcolorclause(&mut self, _ctx: &ScreenDescriptionForegroundColorClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screendescriptionforegroundcolorclause(&mut self, _ctx: &ScreenDescriptionForegroundColorClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screendescriptionbackgroundcolorclause(&mut self, _ctx: &ScreenDescriptionBackgroundColorClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screendescriptionbackgroundcolorclause(&mut self, _ctx: &ScreenDescriptionBackgroundColorClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screendescriptioncontrolclause(&mut self, _ctx: &ScreenDescriptionControlClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screendescriptioncontrolclause(&mut self, _ctx: &ScreenDescriptionControlClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screendescriptionvalueclause(&mut self, _ctx: &ScreenDescriptionValueClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screendescriptionvalueclause(&mut self, _ctx: &ScreenDescriptionValueClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screendescriptionpictureclause(&mut self, _ctx: &ScreenDescriptionPictureClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screendescriptionpictureclause(&mut self, _ctx: &ScreenDescriptionPictureClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screendescriptionfromclause(&mut self, _ctx: &ScreenDescriptionFromClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screendescriptionfromclause(&mut self, _ctx: &ScreenDescriptionFromClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screendescriptiontoclause(&mut self, _ctx: &ScreenDescriptionToClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screendescriptiontoclause(&mut self, _ctx: &ScreenDescriptionToClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screendescriptionusingclause(&mut self, _ctx: &ScreenDescriptionUsingClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screendescriptionusingclause(&mut self, _ctx: &ScreenDescriptionUsingClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screendescriptionusageclause(&mut self, _ctx: &ScreenDescriptionUsageClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screendescriptionusageclause(&mut self, _ctx: &ScreenDescriptionUsageClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screendescriptionblankwhenzeroclause(&mut self, _ctx: &ScreenDescriptionBlankWhenZeroClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screendescriptionblankwhenzeroclause(&mut self, _ctx: &ScreenDescriptionBlankWhenZeroClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screendescriptionjustifiedclause(&mut self, _ctx: &ScreenDescriptionJustifiedClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screendescriptionjustifiedclause(&mut self, _ctx: &ScreenDescriptionJustifiedClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screendescriptionsignclause(&mut self, _ctx: &ScreenDescriptionSignClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screendescriptionsignclause(&mut self, _ctx: &ScreenDescriptionSignClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screendescriptionautoclause(&mut self, _ctx: &ScreenDescriptionAutoClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screendescriptionautoclause(&mut self, _ctx: &ScreenDescriptionAutoClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screendescriptionsecureclause(&mut self, _ctx: &ScreenDescriptionSecureClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screendescriptionsecureclause(&mut self, _ctx: &ScreenDescriptionSecureClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screendescriptionrequiredclause(&mut self, _ctx: &ScreenDescriptionRequiredClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screendescriptionrequiredclause(&mut self, _ctx: &ScreenDescriptionRequiredClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screendescriptionpromptclause(&mut self, _ctx: &ScreenDescriptionPromptClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screendescriptionpromptclause(&mut self, _ctx: &ScreenDescriptionPromptClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screendescriptionpromptoccursclause(&mut self, _ctx: &ScreenDescriptionPromptOccursClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screendescriptionpromptoccursclause(&mut self, _ctx: &ScreenDescriptionPromptOccursClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screendescriptionfullclause(&mut self, _ctx: &ScreenDescriptionFullClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screendescriptionfullclause(&mut self, _ctx: &ScreenDescriptionFullClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screendescriptionzerofillclause(&mut self, _ctx: &ScreenDescriptionZeroFillClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screendescriptionzerofillclause(&mut self, _ctx: &ScreenDescriptionZeroFillClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportsection(&mut self, _ctx: &ReportSectionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportsection(&mut self, _ctx: &ReportSectionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportdescription(&mut self, _ctx: &ReportDescriptionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportdescription(&mut self, _ctx: &ReportDescriptionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportdescriptionentry(&mut self, _ctx: &ReportDescriptionEntryContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportdescriptionentry(&mut self, _ctx: &ReportDescriptionEntryContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportdescriptionglobalclause(&mut self, _ctx: &ReportDescriptionGlobalClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportdescriptionglobalclause(&mut self, _ctx: &ReportDescriptionGlobalClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportdescriptionpagelimitclause(&mut self, _ctx: &ReportDescriptionPageLimitClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportdescriptionpagelimitclause(&mut self, _ctx: &ReportDescriptionPageLimitClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportdescriptionheadingclause(&mut self, _ctx: &ReportDescriptionHeadingClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportdescriptionheadingclause(&mut self, _ctx: &ReportDescriptionHeadingClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportdescriptionfirstdetailclause(&mut self, _ctx: &ReportDescriptionFirstDetailClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportdescriptionfirstdetailclause(&mut self, _ctx: &ReportDescriptionFirstDetailClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportdescriptionlastdetailclause(&mut self, _ctx: &ReportDescriptionLastDetailClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportdescriptionlastdetailclause(&mut self, _ctx: &ReportDescriptionLastDetailClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportdescriptionfootingclause(&mut self, _ctx: &ReportDescriptionFootingClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportdescriptionfootingclause(&mut self, _ctx: &ReportDescriptionFootingClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportgroupdescriptionentry(&mut self, _ctx: &ReportGroupDescriptionEntryContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportgroupdescriptionentry(&mut self, _ctx: &ReportGroupDescriptionEntryContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportgroupdescriptionentryformat1(&mut self, _ctx: &ReportGroupDescriptionEntryFormat1Context<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportgroupdescriptionentryformat1(&mut self, _ctx: &ReportGroupDescriptionEntryFormat1Context<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportgroupdescriptionentryformat2(&mut self, _ctx: &ReportGroupDescriptionEntryFormat2Context<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportgroupdescriptionentryformat2(&mut self, _ctx: &ReportGroupDescriptionEntryFormat2Context<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportgroupdescriptionentryformat3(&mut self, _ctx: &ReportGroupDescriptionEntryFormat3Context<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportgroupdescriptionentryformat3(&mut self, _ctx: &ReportGroupDescriptionEntryFormat3Context<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportgroupblankwhenzeroclause(&mut self, _ctx: &ReportGroupBlankWhenZeroClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportgroupblankwhenzeroclause(&mut self, _ctx: &ReportGroupBlankWhenZeroClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportgroupcolumnnumberclause(&mut self, _ctx: &ReportGroupColumnNumberClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportgroupcolumnnumberclause(&mut self, _ctx: &ReportGroupColumnNumberClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportgroupindicateclause(&mut self, _ctx: &ReportGroupIndicateClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportgroupindicateclause(&mut self, _ctx: &ReportGroupIndicateClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportgroupjustifiedclause(&mut self, _ctx: &ReportGroupJustifiedClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportgroupjustifiedclause(&mut self, _ctx: &ReportGroupJustifiedClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportgrouplinenumberclause(&mut self, _ctx: &ReportGroupLineNumberClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportgrouplinenumberclause(&mut self, _ctx: &ReportGroupLineNumberClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportgrouplinenumbernextpage(&mut self, _ctx: &ReportGroupLineNumberNextPageContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportgrouplinenumbernextpage(&mut self, _ctx: &ReportGroupLineNumberNextPageContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportgrouplinenumberplus(&mut self, _ctx: &ReportGroupLineNumberPlusContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportgrouplinenumberplus(&mut self, _ctx: &ReportGroupLineNumberPlusContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportgroupnextgroupclause(&mut self, _ctx: &ReportGroupNextGroupClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportgroupnextgroupclause(&mut self, _ctx: &ReportGroupNextGroupClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportgroupnextgroupplus(&mut self, _ctx: &ReportGroupNextGroupPlusContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportgroupnextgroupplus(&mut self, _ctx: &ReportGroupNextGroupPlusContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportgroupnextgroupnextpage(&mut self, _ctx: &ReportGroupNextGroupNextPageContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportgroupnextgroupnextpage(&mut self, _ctx: &ReportGroupNextGroupNextPageContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportgrouppictureclause(&mut self, _ctx: &ReportGroupPictureClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportgrouppictureclause(&mut self, _ctx: &ReportGroupPictureClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportgroupresetclause(&mut self, _ctx: &ReportGroupResetClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportgroupresetclause(&mut self, _ctx: &ReportGroupResetClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportgroupsignclause(&mut self, _ctx: &ReportGroupSignClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportgroupsignclause(&mut self, _ctx: &ReportGroupSignClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportgroupsourceclause(&mut self, _ctx: &ReportGroupSourceClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportgroupsourceclause(&mut self, _ctx: &ReportGroupSourceClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportgroupsumclause(&mut self, _ctx: &ReportGroupSumClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportgroupsumclause(&mut self, _ctx: &ReportGroupSumClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportgrouptypeclause(&mut self, _ctx: &ReportGroupTypeClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportgrouptypeclause(&mut self, _ctx: &ReportGroupTypeClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportgrouptypereportheading(&mut self, _ctx: &ReportGroupTypeReportHeadingContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportgrouptypereportheading(&mut self, _ctx: &ReportGroupTypeReportHeadingContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportgrouptypepageheading(&mut self, _ctx: &ReportGroupTypePageHeadingContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportgrouptypepageheading(&mut self, _ctx: &ReportGroupTypePageHeadingContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportgrouptypecontrolheading(&mut self, _ctx: &ReportGroupTypeControlHeadingContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportgrouptypecontrolheading(&mut self, _ctx: &ReportGroupTypeControlHeadingContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportgrouptypedetail(&mut self, _ctx: &ReportGroupTypeDetailContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportgrouptypedetail(&mut self, _ctx: &ReportGroupTypeDetailContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportgrouptypecontrolfooting(&mut self, _ctx: &ReportGroupTypeControlFootingContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportgrouptypecontrolfooting(&mut self, _ctx: &ReportGroupTypeControlFootingContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportgroupusageclause(&mut self, _ctx: &ReportGroupUsageClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportgroupusageclause(&mut self, _ctx: &ReportGroupUsageClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportgrouptypepagefooting(&mut self, _ctx: &ReportGroupTypePageFootingContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportgrouptypepagefooting(&mut self, _ctx: &ReportGroupTypePageFootingContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportgrouptypereportfooting(&mut self, _ctx: &ReportGroupTypeReportFootingContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportgrouptypereportfooting(&mut self, _ctx: &ReportGroupTypeReportFootingContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportgroupvalueclause(&mut self, _ctx: &ReportGroupValueClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportgroupvalueclause(&mut self, _ctx: &ReportGroupValueClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_programlibrarysection(&mut self, _ctx: &ProgramLibrarySectionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_programlibrarysection(&mut self, _ctx: &ProgramLibrarySectionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_librarydescriptionentry(&mut self, _ctx: &LibraryDescriptionEntryContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_librarydescriptionentry(&mut self, _ctx: &LibraryDescriptionEntryContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_librarydescriptionentryformat1(&mut self, _ctx: &LibraryDescriptionEntryFormat1Context<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_librarydescriptionentryformat1(&mut self, _ctx: &LibraryDescriptionEntryFormat1Context<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_librarydescriptionentryformat2(&mut self, _ctx: &LibraryDescriptionEntryFormat2Context<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_librarydescriptionentryformat2(&mut self, _ctx: &LibraryDescriptionEntryFormat2Context<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_libraryattributeclauseformat1(&mut self, _ctx: &LibraryAttributeClauseFormat1Context<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_libraryattributeclauseformat1(&mut self, _ctx: &LibraryAttributeClauseFormat1Context<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_libraryattributeclauseformat2(&mut self, _ctx: &LibraryAttributeClauseFormat2Context<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_libraryattributeclauseformat2(&mut self, _ctx: &LibraryAttributeClauseFormat2Context<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_libraryattributefunction(&mut self, _ctx: &LibraryAttributeFunctionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_libraryattributefunction(&mut self, _ctx: &LibraryAttributeFunctionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_libraryattributeparameter(&mut self, _ctx: &LibraryAttributeParameterContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_libraryattributeparameter(&mut self, _ctx: &LibraryAttributeParameterContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_libraryattributetitle(&mut self, _ctx: &LibraryAttributeTitleContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_libraryattributetitle(&mut self, _ctx: &LibraryAttributeTitleContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_libraryentryprocedureclauseformat1(&mut self, _ctx: &LibraryEntryProcedureClauseFormat1Context<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_libraryentryprocedureclauseformat1(&mut self, _ctx: &LibraryEntryProcedureClauseFormat1Context<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_libraryentryprocedureclauseformat2(&mut self, _ctx: &LibraryEntryProcedureClauseFormat2Context<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_libraryentryprocedureclauseformat2(&mut self, _ctx: &LibraryEntryProcedureClauseFormat2Context<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_libraryentryprocedureforclause(&mut self, _ctx: &LibraryEntryProcedureForClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_libraryentryprocedureforclause(&mut self, _ctx: &LibraryEntryProcedureForClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_libraryentryproceduregivingclause(&mut self, _ctx: &LibraryEntryProcedureGivingClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_libraryentryproceduregivingclause(&mut self, _ctx: &LibraryEntryProcedureGivingClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_libraryentryprocedureusingclause(&mut self, _ctx: &LibraryEntryProcedureUsingClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_libraryentryprocedureusingclause(&mut self, _ctx: &LibraryEntryProcedureUsingClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_libraryentryprocedureusingname(&mut self, _ctx: &LibraryEntryProcedureUsingNameContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_libraryentryprocedureusingname(&mut self, _ctx: &LibraryEntryProcedureUsingNameContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_libraryentryprocedurewithclause(&mut self, _ctx: &LibraryEntryProcedureWithClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_libraryentryprocedurewithclause(&mut self, _ctx: &LibraryEntryProcedureWithClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_libraryentryprocedurewithname(&mut self, _ctx: &LibraryEntryProcedureWithNameContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_libraryentryprocedurewithname(&mut self, _ctx: &LibraryEntryProcedureWithNameContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_libraryiscommonclause(&mut self, _ctx: &LibraryIsCommonClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_libraryiscommonclause(&mut self, _ctx: &LibraryIsCommonClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_libraryisglobalclause(&mut self, _ctx: &LibraryIsGlobalClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_libraryisglobalclause(&mut self, _ctx: &LibraryIsGlobalClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_datadescriptionentry(&mut self, _ctx: &DataDescriptionEntryContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_datadescriptionentry(&mut self, _ctx: &DataDescriptionEntryContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_datadescriptionentryformat1(&mut self, _ctx: &DataDescriptionEntryFormat1Context<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_datadescriptionentryformat1(&mut self, _ctx: &DataDescriptionEntryFormat1Context<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_datadescriptionentryformat2(&mut self, _ctx: &DataDescriptionEntryFormat2Context<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_datadescriptionentryformat2(&mut self, _ctx: &DataDescriptionEntryFormat2Context<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_datadescriptionentryformat3(&mut self, _ctx: &DataDescriptionEntryFormat3Context<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_datadescriptionentryformat3(&mut self, _ctx: &DataDescriptionEntryFormat3Context<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_datadescriptionentryexecsql(&mut self, _ctx: &DataDescriptionEntryExecSqlContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_datadescriptionentryexecsql(&mut self, _ctx: &DataDescriptionEntryExecSqlContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_dataalignedclause(&mut self, _ctx: &DataAlignedClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_dataalignedclause(&mut self, _ctx: &DataAlignedClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_datablankwhenzeroclause(&mut self, _ctx: &DataBlankWhenZeroClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_datablankwhenzeroclause(&mut self, _ctx: &DataBlankWhenZeroClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_datacommonownlocalclause(&mut self, _ctx: &DataCommonOwnLocalClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_datacommonownlocalclause(&mut self, _ctx: &DataCommonOwnLocalClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_dataexternalclause(&mut self, _ctx: &DataExternalClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_dataexternalclause(&mut self, _ctx: &DataExternalClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_dataglobalclause(&mut self, _ctx: &DataGlobalClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_dataglobalclause(&mut self, _ctx: &DataGlobalClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_dataintegerstringclause(&mut self, _ctx: &DataIntegerStringClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_dataintegerstringclause(&mut self, _ctx: &DataIntegerStringClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_datajustifiedclause(&mut self, _ctx: &DataJustifiedClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_datajustifiedclause(&mut self, _ctx: &DataJustifiedClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_dataoccursclause(&mut self, _ctx: &DataOccursClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_dataoccursclause(&mut self, _ctx: &DataOccursClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_dataoccursto(&mut self, _ctx: &DataOccursToContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_dataoccursto(&mut self, _ctx: &DataOccursToContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_dataoccursdepending(&mut self, _ctx: &DataOccursDependingContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_dataoccursdepending(&mut self, _ctx: &DataOccursDependingContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_dataoccurssort(&mut self, _ctx: &DataOccursSortContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_dataoccurssort(&mut self, _ctx: &DataOccursSortContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_dataoccursindexed(&mut self, _ctx: &DataOccursIndexedContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_dataoccursindexed(&mut self, _ctx: &DataOccursIndexedContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_datapictureclause(&mut self, _ctx: &DataPictureClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_datapictureclause(&mut self, _ctx: &DataPictureClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_picturestring(&mut self, _ctx: &PictureStringContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_picturestring(&mut self, _ctx: &PictureStringContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_picturechars(&mut self, _ctx: &PictureCharsContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_picturechars(&mut self, _ctx: &PictureCharsContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_picturecardinality(&mut self, _ctx: &PictureCardinalityContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_picturecardinality(&mut self, _ctx: &PictureCardinalityContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_datareceivedbyclause(&mut self, _ctx: &DataReceivedByClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_datareceivedbyclause(&mut self, _ctx: &DataReceivedByClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_datarecordareaclause(&mut self, _ctx: &DataRecordAreaClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_datarecordareaclause(&mut self, _ctx: &DataRecordAreaClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_dataredefinesclause(&mut self, _ctx: &DataRedefinesClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_dataredefinesclause(&mut self, _ctx: &DataRedefinesClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_datarenamesclause(&mut self, _ctx: &DataRenamesClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_datarenamesclause(&mut self, _ctx: &DataRenamesClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_datasignclause(&mut self, _ctx: &DataSignClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_datasignclause(&mut self, _ctx: &DataSignClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_datasynchronizedclause(&mut self, _ctx: &DataSynchronizedClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_datasynchronizedclause(&mut self, _ctx: &DataSynchronizedClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_datathreadlocalclause(&mut self, _ctx: &DataThreadLocalClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_datathreadlocalclause(&mut self, _ctx: &DataThreadLocalClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_datatypeclause(&mut self, _ctx: &DataTypeClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_datatypeclause(&mut self, _ctx: &DataTypeClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_datatypedefclause(&mut self, _ctx: &DataTypeDefClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_datatypedefclause(&mut self, _ctx: &DataTypeDefClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_datausageclause(&mut self, _ctx: &DataUsageClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_datausageclause(&mut self, _ctx: &DataUsageClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_datausingclause(&mut self, _ctx: &DataUsingClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_datausingclause(&mut self, _ctx: &DataUsingClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_datavalueclause(&mut self, _ctx: &DataValueClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_datavalueclause(&mut self, _ctx: &DataValueClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_datavalueinterval(&mut self, _ctx: &DataValueIntervalContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_datavalueinterval(&mut self, _ctx: &DataValueIntervalContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_datavalueintervalfrom(&mut self, _ctx: &DataValueIntervalFromContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_datavalueintervalfrom(&mut self, _ctx: &DataValueIntervalFromContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_datavalueintervalto(&mut self, _ctx: &DataValueIntervalToContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_datavalueintervalto(&mut self, _ctx: &DataValueIntervalToContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_datawithlowerboundsclause(&mut self, _ctx: &DataWithLowerBoundsClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_datawithlowerboundsclause(&mut self, _ctx: &DataWithLowerBoundsClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_proceduredivision(&mut self, _ctx: &ProcedureDivisionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_proceduredivision(&mut self, _ctx: &ProcedureDivisionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_proceduredivisionusingclause(&mut self, _ctx: &ProcedureDivisionUsingClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_proceduredivisionusingclause(&mut self, _ctx: &ProcedureDivisionUsingClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_proceduredivisiongivingclause(&mut self, _ctx: &ProcedureDivisionGivingClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_proceduredivisiongivingclause(&mut self, _ctx: &ProcedureDivisionGivingClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_proceduredivisionusingparameter(&mut self, _ctx: &ProcedureDivisionUsingParameterContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_proceduredivisionusingparameter(&mut self, _ctx: &ProcedureDivisionUsingParameterContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_proceduredivisionbyreferencephrase(&mut self, _ctx: &ProcedureDivisionByReferencePhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_proceduredivisionbyreferencephrase(&mut self, _ctx: &ProcedureDivisionByReferencePhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_proceduredivisionbyreference(&mut self, _ctx: &ProcedureDivisionByReferenceContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_proceduredivisionbyreference(&mut self, _ctx: &ProcedureDivisionByReferenceContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_proceduredivisionbyvaluephrase(&mut self, _ctx: &ProcedureDivisionByValuePhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_proceduredivisionbyvaluephrase(&mut self, _ctx: &ProcedureDivisionByValuePhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_proceduredivisionbyvalue(&mut self, _ctx: &ProcedureDivisionByValueContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_proceduredivisionbyvalue(&mut self, _ctx: &ProcedureDivisionByValueContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_proceduredeclaratives(&mut self, _ctx: &ProcedureDeclarativesContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_proceduredeclaratives(&mut self, _ctx: &ProcedureDeclarativesContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_proceduredeclarative(&mut self, _ctx: &ProcedureDeclarativeContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_proceduredeclarative(&mut self, _ctx: &ProcedureDeclarativeContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_proceduresectionheader(&mut self, _ctx: &ProcedureSectionHeaderContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_proceduresectionheader(&mut self, _ctx: &ProcedureSectionHeaderContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_proceduredivisionbody(&mut self, _ctx: &ProcedureDivisionBodyContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_proceduredivisionbody(&mut self, _ctx: &ProcedureDivisionBodyContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_proceduresection(&mut self, _ctx: &ProcedureSectionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_proceduresection(&mut self, _ctx: &ProcedureSectionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_paragraphs(&mut self, _ctx: &ParagraphsContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_paragraphs(&mut self, _ctx: &ParagraphsContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_paragraph(&mut self, _ctx: &ParagraphContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_paragraph(&mut self, _ctx: &ParagraphContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_sentence(&mut self, _ctx: &SentenceContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_sentence(&mut self, _ctx: &SentenceContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_statement(&mut self, _ctx: &StatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_statement(&mut self, _ctx: &StatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_acceptstatement(&mut self, _ctx: &AcceptStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_acceptstatement(&mut self, _ctx: &AcceptStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_acceptfromdatestatement(&mut self, _ctx: &AcceptFromDateStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_acceptfromdatestatement(&mut self, _ctx: &AcceptFromDateStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_acceptfrommnemonicstatement(&mut self, _ctx: &AcceptFromMnemonicStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_acceptfrommnemonicstatement(&mut self, _ctx: &AcceptFromMnemonicStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_acceptfromescapekeystatement(&mut self, _ctx: &AcceptFromEscapeKeyStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_acceptfromescapekeystatement(&mut self, _ctx: &AcceptFromEscapeKeyStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_acceptmessagecountstatement(&mut self, _ctx: &AcceptMessageCountStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_acceptmessagecountstatement(&mut self, _ctx: &AcceptMessageCountStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_addstatement(&mut self, _ctx: &AddStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_addstatement(&mut self, _ctx: &AddStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_addtostatement(&mut self, _ctx: &AddToStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_addtostatement(&mut self, _ctx: &AddToStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_addtogivingstatement(&mut self, _ctx: &AddToGivingStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_addtogivingstatement(&mut self, _ctx: &AddToGivingStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_addcorrespondingstatement(&mut self, _ctx: &AddCorrespondingStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_addcorrespondingstatement(&mut self, _ctx: &AddCorrespondingStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_addfrom(&mut self, _ctx: &AddFromContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_addfrom(&mut self, _ctx: &AddFromContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_addto(&mut self, _ctx: &AddToContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_addto(&mut self, _ctx: &AddToContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_addtogiving(&mut self, _ctx: &AddToGivingContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_addtogiving(&mut self, _ctx: &AddToGivingContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_addgiving(&mut self, _ctx: &AddGivingContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_addgiving(&mut self, _ctx: &AddGivingContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_alteredgoto(&mut self, _ctx: &AlteredGoToContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_alteredgoto(&mut self, _ctx: &AlteredGoToContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_alterstatement(&mut self, _ctx: &AlterStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_alterstatement(&mut self, _ctx: &AlterStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_alterproceedto(&mut self, _ctx: &AlterProceedToContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_alterproceedto(&mut self, _ctx: &AlterProceedToContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_callstatement(&mut self, _ctx: &CallStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_callstatement(&mut self, _ctx: &CallStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_callusingphrase(&mut self, _ctx: &CallUsingPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_callusingphrase(&mut self, _ctx: &CallUsingPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_callusingparameter(&mut self, _ctx: &CallUsingParameterContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_callusingparameter(&mut self, _ctx: &CallUsingParameterContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_callbyreferencephrase(&mut self, _ctx: &CallByReferencePhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_callbyreferencephrase(&mut self, _ctx: &CallByReferencePhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_callbyreference(&mut self, _ctx: &CallByReferenceContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_callbyreference(&mut self, _ctx: &CallByReferenceContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_callbyvaluephrase(&mut self, _ctx: &CallByValuePhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_callbyvaluephrase(&mut self, _ctx: &CallByValuePhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_callbyvalue(&mut self, _ctx: &CallByValueContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_callbyvalue(&mut self, _ctx: &CallByValueContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_callbycontentphrase(&mut self, _ctx: &CallByContentPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_callbycontentphrase(&mut self, _ctx: &CallByContentPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_callbycontent(&mut self, _ctx: &CallByContentContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_callbycontent(&mut self, _ctx: &CallByContentContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_callgivingphrase(&mut self, _ctx: &CallGivingPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_callgivingphrase(&mut self, _ctx: &CallGivingPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_cancelstatement(&mut self, _ctx: &CancelStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_cancelstatement(&mut self, _ctx: &CancelStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_cancelcall(&mut self, _ctx: &CancelCallContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_cancelcall(&mut self, _ctx: &CancelCallContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_closestatement(&mut self, _ctx: &CloseStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_closestatement(&mut self, _ctx: &CloseStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_closefile(&mut self, _ctx: &CloseFileContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_closefile(&mut self, _ctx: &CloseFileContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_closereelunitstatement(&mut self, _ctx: &CloseReelUnitStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_closereelunitstatement(&mut self, _ctx: &CloseReelUnitStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_closerelativestatement(&mut self, _ctx: &CloseRelativeStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_closerelativestatement(&mut self, _ctx: &CloseRelativeStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_closeportfileiostatement(&mut self, _ctx: &ClosePortFileIOStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_closeportfileiostatement(&mut self, _ctx: &ClosePortFileIOStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_closeportfileiousing(&mut self, _ctx: &ClosePortFileIOUsingContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_closeportfileiousing(&mut self, _ctx: &ClosePortFileIOUsingContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_closeportfileiousingclosedisposition(&mut self, _ctx: &ClosePortFileIOUsingCloseDispositionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_closeportfileiousingclosedisposition(&mut self, _ctx: &ClosePortFileIOUsingCloseDispositionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_closeportfileiousingassociateddata(&mut self, _ctx: &ClosePortFileIOUsingAssociatedDataContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_closeportfileiousingassociateddata(&mut self, _ctx: &ClosePortFileIOUsingAssociatedDataContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_closeportfileiousingassociateddatalength(&mut self, _ctx: &ClosePortFileIOUsingAssociatedDataLengthContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_closeportfileiousingassociateddatalength(&mut self, _ctx: &ClosePortFileIOUsingAssociatedDataLengthContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_computestatement(&mut self, _ctx: &ComputeStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_computestatement(&mut self, _ctx: &ComputeStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_computestore(&mut self, _ctx: &ComputeStoreContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_computestore(&mut self, _ctx: &ComputeStoreContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_continuestatement(&mut self, _ctx: &ContinueStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_continuestatement(&mut self, _ctx: &ContinueStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_deletestatement(&mut self, _ctx: &DeleteStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_deletestatement(&mut self, _ctx: &DeleteStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_disablestatement(&mut self, _ctx: &DisableStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_disablestatement(&mut self, _ctx: &DisableStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_displaystatement(&mut self, _ctx: &DisplayStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_displaystatement(&mut self, _ctx: &DisplayStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_displayoperand(&mut self, _ctx: &DisplayOperandContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_displayoperand(&mut self, _ctx: &DisplayOperandContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_displayat(&mut self, _ctx: &DisplayAtContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_displayat(&mut self, _ctx: &DisplayAtContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_displayupon(&mut self, _ctx: &DisplayUponContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_displayupon(&mut self, _ctx: &DisplayUponContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_displaywith(&mut self, _ctx: &DisplayWithContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_displaywith(&mut self, _ctx: &DisplayWithContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_dividestatement(&mut self, _ctx: &DivideStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_dividestatement(&mut self, _ctx: &DivideStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_divideintostatement(&mut self, _ctx: &DivideIntoStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_divideintostatement(&mut self, _ctx: &DivideIntoStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_divideintogivingstatement(&mut self, _ctx: &DivideIntoGivingStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_divideintogivingstatement(&mut self, _ctx: &DivideIntoGivingStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_dividebygivingstatement(&mut self, _ctx: &DivideByGivingStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_dividebygivingstatement(&mut self, _ctx: &DivideByGivingStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_dividegivingphrase(&mut self, _ctx: &DivideGivingPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_dividegivingphrase(&mut self, _ctx: &DivideGivingPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_divideinto(&mut self, _ctx: &DivideIntoContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_divideinto(&mut self, _ctx: &DivideIntoContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_dividegiving(&mut self, _ctx: &DivideGivingContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_dividegiving(&mut self, _ctx: &DivideGivingContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_divideremainder(&mut self, _ctx: &DivideRemainderContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_divideremainder(&mut self, _ctx: &DivideRemainderContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_enablestatement(&mut self, _ctx: &EnableStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_enablestatement(&mut self, _ctx: &EnableStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_entrystatement(&mut self, _ctx: &EntryStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_entrystatement(&mut self, _ctx: &EntryStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_evaluatestatement(&mut self, _ctx: &EvaluateStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_evaluatestatement(&mut self, _ctx: &EvaluateStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_evaluateselect(&mut self, _ctx: &EvaluateSelectContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_evaluateselect(&mut self, _ctx: &EvaluateSelectContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_evaluatealsoselect(&mut self, _ctx: &EvaluateAlsoSelectContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_evaluatealsoselect(&mut self, _ctx: &EvaluateAlsoSelectContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_evaluatewhenphrase(&mut self, _ctx: &EvaluateWhenPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_evaluatewhenphrase(&mut self, _ctx: &EvaluateWhenPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_evaluatewhen(&mut self, _ctx: &EvaluateWhenContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_evaluatewhen(&mut self, _ctx: &EvaluateWhenContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_evaluatecondition(&mut self, _ctx: &EvaluateConditionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_evaluatecondition(&mut self, _ctx: &EvaluateConditionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_evaluatethrough(&mut self, _ctx: &EvaluateThroughContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_evaluatethrough(&mut self, _ctx: &EvaluateThroughContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_evaluatealsocondition(&mut self, _ctx: &EvaluateAlsoConditionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_evaluatealsocondition(&mut self, _ctx: &EvaluateAlsoConditionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_evaluatewhenother(&mut self, _ctx: &EvaluateWhenOtherContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_evaluatewhenother(&mut self, _ctx: &EvaluateWhenOtherContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_evaluatevalue(&mut self, _ctx: &EvaluateValueContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_evaluatevalue(&mut self, _ctx: &EvaluateValueContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_execcicsstatement(&mut self, _ctx: &ExecCicsStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_execcicsstatement(&mut self, _ctx: &ExecCicsStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_execsqlstatement(&mut self, _ctx: &ExecSqlStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_execsqlstatement(&mut self, _ctx: &ExecSqlStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_execsqlimsstatement(&mut self, _ctx: &ExecSqlImsStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_execsqlimsstatement(&mut self, _ctx: &ExecSqlImsStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_exhibitstatement(&mut self, _ctx: &ExhibitStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_exhibitstatement(&mut self, _ctx: &ExhibitStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_exhibitoperand(&mut self, _ctx: &ExhibitOperandContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_exhibitoperand(&mut self, _ctx: &ExhibitOperandContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_exitstatement(&mut self, _ctx: &ExitStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_exitstatement(&mut self, _ctx: &ExitStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_generatestatement(&mut self, _ctx: &GenerateStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_generatestatement(&mut self, _ctx: &GenerateStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_gobackstatement(&mut self, _ctx: &GobackStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_gobackstatement(&mut self, _ctx: &GobackStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_gotostatement(&mut self, _ctx: &GoToStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_gotostatement(&mut self, _ctx: &GoToStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_gotostatementsimple(&mut self, _ctx: &GoToStatementSimpleContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_gotostatementsimple(&mut self, _ctx: &GoToStatementSimpleContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_gotodependingonstatement(&mut self, _ctx: &GoToDependingOnStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_gotodependingonstatement(&mut self, _ctx: &GoToDependingOnStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_ifstatement(&mut self, _ctx: &IfStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_ifstatement(&mut self, _ctx: &IfStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_ifthen(&mut self, _ctx: &IfThenContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_ifthen(&mut self, _ctx: &IfThenContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_ifelse(&mut self, _ctx: &IfElseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_ifelse(&mut self, _ctx: &IfElseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_initializestatement(&mut self, _ctx: &InitializeStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_initializestatement(&mut self, _ctx: &InitializeStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_initializereplacingphrase(&mut self, _ctx: &InitializeReplacingPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_initializereplacingphrase(&mut self, _ctx: &InitializeReplacingPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_initializereplacingby(&mut self, _ctx: &InitializeReplacingByContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_initializereplacingby(&mut self, _ctx: &InitializeReplacingByContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_initiatestatement(&mut self, _ctx: &InitiateStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_initiatestatement(&mut self, _ctx: &InitiateStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_inspectstatement(&mut self, _ctx: &InspectStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_inspectstatement(&mut self, _ctx: &InspectStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_inspecttallyingphrase(&mut self, _ctx: &InspectTallyingPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_inspecttallyingphrase(&mut self, _ctx: &InspectTallyingPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_inspectreplacingphrase(&mut self, _ctx: &InspectReplacingPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_inspectreplacingphrase(&mut self, _ctx: &InspectReplacingPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_inspecttallyingreplacingphrase(&mut self, _ctx: &InspectTallyingReplacingPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_inspecttallyingreplacingphrase(&mut self, _ctx: &InspectTallyingReplacingPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_inspectconvertingphrase(&mut self, _ctx: &InspectConvertingPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_inspectconvertingphrase(&mut self, _ctx: &InspectConvertingPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_inspectfor(&mut self, _ctx: &InspectForContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_inspectfor(&mut self, _ctx: &InspectForContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_inspectcharacters(&mut self, _ctx: &InspectCharactersContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_inspectcharacters(&mut self, _ctx: &InspectCharactersContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_inspectreplacingcharacters(&mut self, _ctx: &InspectReplacingCharactersContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_inspectreplacingcharacters(&mut self, _ctx: &InspectReplacingCharactersContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_inspectallleadings(&mut self, _ctx: &InspectAllLeadingsContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_inspectallleadings(&mut self, _ctx: &InspectAllLeadingsContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_inspectreplacingallleadings(&mut self, _ctx: &InspectReplacingAllLeadingsContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_inspectreplacingallleadings(&mut self, _ctx: &InspectReplacingAllLeadingsContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_inspectallleading(&mut self, _ctx: &InspectAllLeadingContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_inspectallleading(&mut self, _ctx: &InspectAllLeadingContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_inspectreplacingallleading(&mut self, _ctx: &InspectReplacingAllLeadingContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_inspectreplacingallleading(&mut self, _ctx: &InspectReplacingAllLeadingContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_inspectby(&mut self, _ctx: &InspectByContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_inspectby(&mut self, _ctx: &InspectByContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_inspectto(&mut self, _ctx: &InspectToContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_inspectto(&mut self, _ctx: &InspectToContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_inspectbeforeafter(&mut self, _ctx: &InspectBeforeAfterContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_inspectbeforeafter(&mut self, _ctx: &InspectBeforeAfterContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_mergestatement(&mut self, _ctx: &MergeStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_mergestatement(&mut self, _ctx: &MergeStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_mergeonkeyclause(&mut self, _ctx: &MergeOnKeyClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_mergeonkeyclause(&mut self, _ctx: &MergeOnKeyClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_mergecollatingsequencephrase(&mut self, _ctx: &MergeCollatingSequencePhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_mergecollatingsequencephrase(&mut self, _ctx: &MergeCollatingSequencePhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_mergecollatingalphanumeric(&mut self, _ctx: &MergeCollatingAlphanumericContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_mergecollatingalphanumeric(&mut self, _ctx: &MergeCollatingAlphanumericContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_mergecollatingnational(&mut self, _ctx: &MergeCollatingNationalContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_mergecollatingnational(&mut self, _ctx: &MergeCollatingNationalContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_mergeusing(&mut self, _ctx: &MergeUsingContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_mergeusing(&mut self, _ctx: &MergeUsingContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_mergeoutputprocedurephrase(&mut self, _ctx: &MergeOutputProcedurePhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_mergeoutputprocedurephrase(&mut self, _ctx: &MergeOutputProcedurePhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_mergeoutputthrough(&mut self, _ctx: &MergeOutputThroughContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_mergeoutputthrough(&mut self, _ctx: &MergeOutputThroughContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_mergegivingphrase(&mut self, _ctx: &MergeGivingPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_mergegivingphrase(&mut self, _ctx: &MergeGivingPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_mergegiving(&mut self, _ctx: &MergeGivingContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_mergegiving(&mut self, _ctx: &MergeGivingContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_movestatement(&mut self, _ctx: &MoveStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_movestatement(&mut self, _ctx: &MoveStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_movetostatement(&mut self, _ctx: &MoveToStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_movetostatement(&mut self, _ctx: &MoveToStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_movetosendingarea(&mut self, _ctx: &MoveToSendingAreaContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_movetosendingarea(&mut self, _ctx: &MoveToSendingAreaContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_movecorrespondingtostatement(&mut self, _ctx: &MoveCorrespondingToStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_movecorrespondingtostatement(&mut self, _ctx: &MoveCorrespondingToStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_movecorrespondingtosendingarea(&mut self, _ctx: &MoveCorrespondingToSendingAreaContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_movecorrespondingtosendingarea(&mut self, _ctx: &MoveCorrespondingToSendingAreaContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_multiplystatement(&mut self, _ctx: &MultiplyStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_multiplystatement(&mut self, _ctx: &MultiplyStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_multiplyregular(&mut self, _ctx: &MultiplyRegularContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_multiplyregular(&mut self, _ctx: &MultiplyRegularContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_multiplyregularoperand(&mut self, _ctx: &MultiplyRegularOperandContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_multiplyregularoperand(&mut self, _ctx: &MultiplyRegularOperandContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_multiplygiving(&mut self, _ctx: &MultiplyGivingContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_multiplygiving(&mut self, _ctx: &MultiplyGivingContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_multiplygivingoperand(&mut self, _ctx: &MultiplyGivingOperandContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_multiplygivingoperand(&mut self, _ctx: &MultiplyGivingOperandContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_multiplygivingresult(&mut self, _ctx: &MultiplyGivingResultContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_multiplygivingresult(&mut self, _ctx: &MultiplyGivingResultContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_nextsentencestatement(&mut self, _ctx: &NextSentenceStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_nextsentencestatement(&mut self, _ctx: &NextSentenceStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_openstatement(&mut self, _ctx: &OpenStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_openstatement(&mut self, _ctx: &OpenStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_openinputstatement(&mut self, _ctx: &OpenInputStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_openinputstatement(&mut self, _ctx: &OpenInputStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_openinput(&mut self, _ctx: &OpenInputContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_openinput(&mut self, _ctx: &OpenInputContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_openoutputstatement(&mut self, _ctx: &OpenOutputStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_openoutputstatement(&mut self, _ctx: &OpenOutputStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_openoutput(&mut self, _ctx: &OpenOutputContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_openoutput(&mut self, _ctx: &OpenOutputContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_openiostatement(&mut self, _ctx: &OpenIOStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_openiostatement(&mut self, _ctx: &OpenIOStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_openextendstatement(&mut self, _ctx: &OpenExtendStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_openextendstatement(&mut self, _ctx: &OpenExtendStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_performstatement(&mut self, _ctx: &PerformStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_performstatement(&mut self, _ctx: &PerformStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_performinlinestatement(&mut self, _ctx: &PerformInlineStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_performinlinestatement(&mut self, _ctx: &PerformInlineStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_performprocedurestatement(&mut self, _ctx: &PerformProcedureStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_performprocedurestatement(&mut self, _ctx: &PerformProcedureStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_performtype(&mut self, _ctx: &PerformTypeContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_performtype(&mut self, _ctx: &PerformTypeContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_performtimes(&mut self, _ctx: &PerformTimesContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_performtimes(&mut self, _ctx: &PerformTimesContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_performuntil(&mut self, _ctx: &PerformUntilContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_performuntil(&mut self, _ctx: &PerformUntilContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_performvarying(&mut self, _ctx: &PerformVaryingContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_performvarying(&mut self, _ctx: &PerformVaryingContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_performvaryingclause(&mut self, _ctx: &PerformVaryingClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_performvaryingclause(&mut self, _ctx: &PerformVaryingClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_performvaryingphrase(&mut self, _ctx: &PerformVaryingPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_performvaryingphrase(&mut self, _ctx: &PerformVaryingPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_performafter(&mut self, _ctx: &PerformAfterContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_performafter(&mut self, _ctx: &PerformAfterContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_performfrom(&mut self, _ctx: &PerformFromContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_performfrom(&mut self, _ctx: &PerformFromContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_performby(&mut self, _ctx: &PerformByContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_performby(&mut self, _ctx: &PerformByContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_performtestclause(&mut self, _ctx: &PerformTestClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_performtestclause(&mut self, _ctx: &PerformTestClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_purgestatement(&mut self, _ctx: &PurgeStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_purgestatement(&mut self, _ctx: &PurgeStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_readstatement(&mut self, _ctx: &ReadStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_readstatement(&mut self, _ctx: &ReadStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_readinto(&mut self, _ctx: &ReadIntoContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_readinto(&mut self, _ctx: &ReadIntoContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_readwith(&mut self, _ctx: &ReadWithContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_readwith(&mut self, _ctx: &ReadWithContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_readkey(&mut self, _ctx: &ReadKeyContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_readkey(&mut self, _ctx: &ReadKeyContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_receivestatement(&mut self, _ctx: &ReceiveStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_receivestatement(&mut self, _ctx: &ReceiveStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_receivefromstatement(&mut self, _ctx: &ReceiveFromStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_receivefromstatement(&mut self, _ctx: &ReceiveFromStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_receivefrom(&mut self, _ctx: &ReceiveFromContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_receivefrom(&mut self, _ctx: &ReceiveFromContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_receiveintostatement(&mut self, _ctx: &ReceiveIntoStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_receiveintostatement(&mut self, _ctx: &ReceiveIntoStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_receivenodata(&mut self, _ctx: &ReceiveNoDataContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_receivenodata(&mut self, _ctx: &ReceiveNoDataContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_receivewithdata(&mut self, _ctx: &ReceiveWithDataContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_receivewithdata(&mut self, _ctx: &ReceiveWithDataContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_receivebefore(&mut self, _ctx: &ReceiveBeforeContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_receivebefore(&mut self, _ctx: &ReceiveBeforeContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_receivewith(&mut self, _ctx: &ReceiveWithContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_receivewith(&mut self, _ctx: &ReceiveWithContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_receivethread(&mut self, _ctx: &ReceiveThreadContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_receivethread(&mut self, _ctx: &ReceiveThreadContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_receivesize(&mut self, _ctx: &ReceiveSizeContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_receivesize(&mut self, _ctx: &ReceiveSizeContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_receivestatus(&mut self, _ctx: &ReceiveStatusContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_receivestatus(&mut self, _ctx: &ReceiveStatusContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_releasestatement(&mut self, _ctx: &ReleaseStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_releasestatement(&mut self, _ctx: &ReleaseStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_returnstatement(&mut self, _ctx: &ReturnStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_returnstatement(&mut self, _ctx: &ReturnStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_returninto(&mut self, _ctx: &ReturnIntoContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_returninto(&mut self, _ctx: &ReturnIntoContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_rewritestatement(&mut self, _ctx: &RewriteStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_rewritestatement(&mut self, _ctx: &RewriteStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_rewritefrom(&mut self, _ctx: &RewriteFromContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_rewritefrom(&mut self, _ctx: &RewriteFromContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_searchstatement(&mut self, _ctx: &SearchStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_searchstatement(&mut self, _ctx: &SearchStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_searchvarying(&mut self, _ctx: &SearchVaryingContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_searchvarying(&mut self, _ctx: &SearchVaryingContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_searchwhen(&mut self, _ctx: &SearchWhenContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_searchwhen(&mut self, _ctx: &SearchWhenContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_sendstatement(&mut self, _ctx: &SendStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_sendstatement(&mut self, _ctx: &SendStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_sendstatementsync(&mut self, _ctx: &SendStatementSyncContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_sendstatementsync(&mut self, _ctx: &SendStatementSyncContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_sendstatementasync(&mut self, _ctx: &SendStatementAsyncContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_sendstatementasync(&mut self, _ctx: &SendStatementAsyncContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_sendfromphrase(&mut self, _ctx: &SendFromPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_sendfromphrase(&mut self, _ctx: &SendFromPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_sendwithphrase(&mut self, _ctx: &SendWithPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_sendwithphrase(&mut self, _ctx: &SendWithPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_sendreplacingphrase(&mut self, _ctx: &SendReplacingPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_sendreplacingphrase(&mut self, _ctx: &SendReplacingPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_sendadvancingphrase(&mut self, _ctx: &SendAdvancingPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_sendadvancingphrase(&mut self, _ctx: &SendAdvancingPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_sendadvancingpage(&mut self, _ctx: &SendAdvancingPageContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_sendadvancingpage(&mut self, _ctx: &SendAdvancingPageContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_sendadvancinglines(&mut self, _ctx: &SendAdvancingLinesContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_sendadvancinglines(&mut self, _ctx: &SendAdvancingLinesContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_sendadvancingmnemonic(&mut self, _ctx: &SendAdvancingMnemonicContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_sendadvancingmnemonic(&mut self, _ctx: &SendAdvancingMnemonicContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_setstatement(&mut self, _ctx: &SetStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_setstatement(&mut self, _ctx: &SetStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_settostatement(&mut self, _ctx: &SetToStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_settostatement(&mut self, _ctx: &SetToStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_setupdownbystatement(&mut self, _ctx: &SetUpDownByStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_setupdownbystatement(&mut self, _ctx: &SetUpDownByStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_setto(&mut self, _ctx: &SetToContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_setto(&mut self, _ctx: &SetToContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_settovalue(&mut self, _ctx: &SetToValueContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_settovalue(&mut self, _ctx: &SetToValueContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_setbyvalue(&mut self, _ctx: &SetByValueContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_setbyvalue(&mut self, _ctx: &SetByValueContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_sortstatement(&mut self, _ctx: &SortStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_sortstatement(&mut self, _ctx: &SortStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_sortonkeyclause(&mut self, _ctx: &SortOnKeyClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_sortonkeyclause(&mut self, _ctx: &SortOnKeyClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_sortduplicatesphrase(&mut self, _ctx: &SortDuplicatesPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_sortduplicatesphrase(&mut self, _ctx: &SortDuplicatesPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_sortcollatingsequencephrase(&mut self, _ctx: &SortCollatingSequencePhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_sortcollatingsequencephrase(&mut self, _ctx: &SortCollatingSequencePhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_sortcollatingalphanumeric(&mut self, _ctx: &SortCollatingAlphanumericContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_sortcollatingalphanumeric(&mut self, _ctx: &SortCollatingAlphanumericContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_sortcollatingnational(&mut self, _ctx: &SortCollatingNationalContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_sortcollatingnational(&mut self, _ctx: &SortCollatingNationalContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_sortinputprocedurephrase(&mut self, _ctx: &SortInputProcedurePhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_sortinputprocedurephrase(&mut self, _ctx: &SortInputProcedurePhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_sortinputthrough(&mut self, _ctx: &SortInputThroughContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_sortinputthrough(&mut self, _ctx: &SortInputThroughContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_sortusing(&mut self, _ctx: &SortUsingContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_sortusing(&mut self, _ctx: &SortUsingContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_sortoutputprocedurephrase(&mut self, _ctx: &SortOutputProcedurePhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_sortoutputprocedurephrase(&mut self, _ctx: &SortOutputProcedurePhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_sortoutputthrough(&mut self, _ctx: &SortOutputThroughContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_sortoutputthrough(&mut self, _ctx: &SortOutputThroughContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_sortgivingphrase(&mut self, _ctx: &SortGivingPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_sortgivingphrase(&mut self, _ctx: &SortGivingPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_sortgiving(&mut self, _ctx: &SortGivingContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_sortgiving(&mut self, _ctx: &SortGivingContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_startstatement(&mut self, _ctx: &StartStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_startstatement(&mut self, _ctx: &StartStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_startkey(&mut self, _ctx: &StartKeyContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_startkey(&mut self, _ctx: &StartKeyContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_stopstatement(&mut self, _ctx: &StopStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_stopstatement(&mut self, _ctx: &StopStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_stopstatementgiving(&mut self, _ctx: &StopStatementGivingContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_stopstatementgiving(&mut self, _ctx: &StopStatementGivingContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_stringstatement(&mut self, _ctx: &StringStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_stringstatement(&mut self, _ctx: &StringStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_stringsendingphrase(&mut self, _ctx: &StringSendingPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_stringsendingphrase(&mut self, _ctx: &StringSendingPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_stringsending(&mut self, _ctx: &StringSendingContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_stringsending(&mut self, _ctx: &StringSendingContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_stringdelimitedbyphrase(&mut self, _ctx: &StringDelimitedByPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_stringdelimitedbyphrase(&mut self, _ctx: &StringDelimitedByPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_stringforphrase(&mut self, _ctx: &StringForPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_stringforphrase(&mut self, _ctx: &StringForPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_stringintophrase(&mut self, _ctx: &StringIntoPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_stringintophrase(&mut self, _ctx: &StringIntoPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_stringwithpointerphrase(&mut self, _ctx: &StringWithPointerPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_stringwithpointerphrase(&mut self, _ctx: &StringWithPointerPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_subtractstatement(&mut self, _ctx: &SubtractStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_subtractstatement(&mut self, _ctx: &SubtractStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_subtractfromstatement(&mut self, _ctx: &SubtractFromStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_subtractfromstatement(&mut self, _ctx: &SubtractFromStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_subtractfromgivingstatement(&mut self, _ctx: &SubtractFromGivingStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_subtractfromgivingstatement(&mut self, _ctx: &SubtractFromGivingStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_subtractcorrespondingstatement(&mut self, _ctx: &SubtractCorrespondingStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_subtractcorrespondingstatement(&mut self, _ctx: &SubtractCorrespondingStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_subtractsubtrahend(&mut self, _ctx: &SubtractSubtrahendContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_subtractsubtrahend(&mut self, _ctx: &SubtractSubtrahendContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_subtractminuend(&mut self, _ctx: &SubtractMinuendContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_subtractminuend(&mut self, _ctx: &SubtractMinuendContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_subtractminuendgiving(&mut self, _ctx: &SubtractMinuendGivingContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_subtractminuendgiving(&mut self, _ctx: &SubtractMinuendGivingContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_subtractgiving(&mut self, _ctx: &SubtractGivingContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_subtractgiving(&mut self, _ctx: &SubtractGivingContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_subtractminuendcorresponding(&mut self, _ctx: &SubtractMinuendCorrespondingContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_subtractminuendcorresponding(&mut self, _ctx: &SubtractMinuendCorrespondingContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_terminatestatement(&mut self, _ctx: &TerminateStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_terminatestatement(&mut self, _ctx: &TerminateStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_unstringstatement(&mut self, _ctx: &UnstringStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_unstringstatement(&mut self, _ctx: &UnstringStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_unstringsendingphrase(&mut self, _ctx: &UnstringSendingPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_unstringsendingphrase(&mut self, _ctx: &UnstringSendingPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_unstringdelimitedbyphrase(&mut self, _ctx: &UnstringDelimitedByPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_unstringdelimitedbyphrase(&mut self, _ctx: &UnstringDelimitedByPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_unstringorallphrase(&mut self, _ctx: &UnstringOrAllPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_unstringorallphrase(&mut self, _ctx: &UnstringOrAllPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_unstringintophrase(&mut self, _ctx: &UnstringIntoPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_unstringintophrase(&mut self, _ctx: &UnstringIntoPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_unstringinto(&mut self, _ctx: &UnstringIntoContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_unstringinto(&mut self, _ctx: &UnstringIntoContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_unstringdelimiterin(&mut self, _ctx: &UnstringDelimiterInContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_unstringdelimiterin(&mut self, _ctx: &UnstringDelimiterInContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_unstringcountin(&mut self, _ctx: &UnstringCountInContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_unstringcountin(&mut self, _ctx: &UnstringCountInContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_unstringwithpointerphrase(&mut self, _ctx: &UnstringWithPointerPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_unstringwithpointerphrase(&mut self, _ctx: &UnstringWithPointerPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_unstringtallyingphrase(&mut self, _ctx: &UnstringTallyingPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_unstringtallyingphrase(&mut self, _ctx: &UnstringTallyingPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_usestatement(&mut self, _ctx: &UseStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_usestatement(&mut self, _ctx: &UseStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_useafterclause(&mut self, _ctx: &UseAfterClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_useafterclause(&mut self, _ctx: &UseAfterClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_useafteron(&mut self, _ctx: &UseAfterOnContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_useafteron(&mut self, _ctx: &UseAfterOnContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_usedebugclause(&mut self, _ctx: &UseDebugClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_usedebugclause(&mut self, _ctx: &UseDebugClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_usedebugon(&mut self, _ctx: &UseDebugOnContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_usedebugon(&mut self, _ctx: &UseDebugOnContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_writestatement(&mut self, _ctx: &WriteStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_writestatement(&mut self, _ctx: &WriteStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_writefromphrase(&mut self, _ctx: &WriteFromPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_writefromphrase(&mut self, _ctx: &WriteFromPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_writeadvancingphrase(&mut self, _ctx: &WriteAdvancingPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_writeadvancingphrase(&mut self, _ctx: &WriteAdvancingPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_writeadvancingpage(&mut self, _ctx: &WriteAdvancingPageContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_writeadvancingpage(&mut self, _ctx: &WriteAdvancingPageContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_writeadvancinglines(&mut self, _ctx: &WriteAdvancingLinesContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_writeadvancinglines(&mut self, _ctx: &WriteAdvancingLinesContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_writeadvancingmnemonic(&mut self, _ctx: &WriteAdvancingMnemonicContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_writeadvancingmnemonic(&mut self, _ctx: &WriteAdvancingMnemonicContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_writeatendofpagephrase(&mut self, _ctx: &WriteAtEndOfPagePhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_writeatendofpagephrase(&mut self, _ctx: &WriteAtEndOfPagePhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_writenotatendofpagephrase(&mut self, _ctx: &WriteNotAtEndOfPagePhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_writenotatendofpagephrase(&mut self, _ctx: &WriteNotAtEndOfPagePhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_atendphrase(&mut self, _ctx: &AtEndPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_atendphrase(&mut self, _ctx: &AtEndPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_notatendphrase(&mut self, _ctx: &NotAtEndPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_notatendphrase(&mut self, _ctx: &NotAtEndPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_invalidkeyphrase(&mut self, _ctx: &InvalidKeyPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_invalidkeyphrase(&mut self, _ctx: &InvalidKeyPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_notinvalidkeyphrase(&mut self, _ctx: &NotInvalidKeyPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_notinvalidkeyphrase(&mut self, _ctx: &NotInvalidKeyPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_onoverflowphrase(&mut self, _ctx: &OnOverflowPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_onoverflowphrase(&mut self, _ctx: &OnOverflowPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_notonoverflowphrase(&mut self, _ctx: &NotOnOverflowPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_notonoverflowphrase(&mut self, _ctx: &NotOnOverflowPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_onsizeerrorphrase(&mut self, _ctx: &OnSizeErrorPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_onsizeerrorphrase(&mut self, _ctx: &OnSizeErrorPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_notonsizeerrorphrase(&mut self, _ctx: &NotOnSizeErrorPhraseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_notonsizeerrorphrase(&mut self, _ctx: &NotOnSizeErrorPhraseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_onexceptionclause(&mut self, _ctx: &OnExceptionClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_onexceptionclause(&mut self, _ctx: &OnExceptionClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_notonexceptionclause(&mut self, _ctx: &NotOnExceptionClauseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_notonexceptionclause(&mut self, _ctx: &NotOnExceptionClauseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_arithmeticexpression(&mut self, _ctx: &ArithmeticExpressionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_arithmeticexpression(&mut self, _ctx: &ArithmeticExpressionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_plusminus(&mut self, _ctx: &PlusMinusContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_plusminus(&mut self, _ctx: &PlusMinusContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_multdivs(&mut self, _ctx: &MultDivsContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_multdivs(&mut self, _ctx: &MultDivsContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_multdiv(&mut self, _ctx: &MultDivContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_multdiv(&mut self, _ctx: &MultDivContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_powers(&mut self, _ctx: &PowersContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_powers(&mut self, _ctx: &PowersContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_power(&mut self, _ctx: &PowerContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_power(&mut self, _ctx: &PowerContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_basis(&mut self, _ctx: &BasisContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_basis(&mut self, _ctx: &BasisContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_condition(&mut self, _ctx: &ConditionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_condition(&mut self, _ctx: &ConditionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_andorcondition(&mut self, _ctx: &AndOrConditionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_andorcondition(&mut self, _ctx: &AndOrConditionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_combinablecondition(&mut self, _ctx: &CombinableConditionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_combinablecondition(&mut self, _ctx: &CombinableConditionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_simplecondition(&mut self, _ctx: &SimpleConditionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_simplecondition(&mut self, _ctx: &SimpleConditionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_classcondition(&mut self, _ctx: &ClassConditionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_classcondition(&mut self, _ctx: &ClassConditionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_conditionnamereference(&mut self, _ctx: &ConditionNameReferenceContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_conditionnamereference(&mut self, _ctx: &ConditionNameReferenceContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_conditionnamesubscriptreference(&mut self, _ctx: &ConditionNameSubscriptReferenceContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_conditionnamesubscriptreference(&mut self, _ctx: &ConditionNameSubscriptReferenceContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_relationcondition(&mut self, _ctx: &RelationConditionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_relationcondition(&mut self, _ctx: &RelationConditionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_relationsigncondition(&mut self, _ctx: &RelationSignConditionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_relationsigncondition(&mut self, _ctx: &RelationSignConditionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_relationarithmeticcomparison(&mut self, _ctx: &RelationArithmeticComparisonContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_relationarithmeticcomparison(&mut self, _ctx: &RelationArithmeticComparisonContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_relationcombinedcomparison(&mut self, _ctx: &RelationCombinedComparisonContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_relationcombinedcomparison(&mut self, _ctx: &RelationCombinedComparisonContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_relationcombinedcondition(&mut self, _ctx: &RelationCombinedConditionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_relationcombinedcondition(&mut self, _ctx: &RelationCombinedConditionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_relationaloperator(&mut self, _ctx: &RelationalOperatorContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_relationaloperator(&mut self, _ctx: &RelationalOperatorContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_abbreviation(&mut self, _ctx: &AbbreviationContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_abbreviation(&mut self, _ctx: &AbbreviationContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_identifier(&mut self, _ctx: &IdentifierContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_identifier(&mut self, _ctx: &IdentifierContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_tablecall(&mut self, _ctx: &TableCallContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_tablecall(&mut self, _ctx: &TableCallContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_functioncall(&mut self, _ctx: &FunctionCallContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_functioncall(&mut self, _ctx: &FunctionCallContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_referencemodifier(&mut self, _ctx: &ReferenceModifierContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_referencemodifier(&mut self, _ctx: &ReferenceModifierContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_characterposition(&mut self, _ctx: &CharacterPositionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_characterposition(&mut self, _ctx: &CharacterPositionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_length(&mut self, _ctx: &LengthContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_length(&mut self, _ctx: &LengthContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_subscript(&mut self, _ctx: &SubscriptContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_subscript(&mut self, _ctx: &SubscriptContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_argument(&mut self, _ctx: &ArgumentContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_argument(&mut self, _ctx: &ArgumentContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_qualifieddataname(&mut self, _ctx: &QualifiedDataNameContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_qualifieddataname(&mut self, _ctx: &QualifiedDataNameContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_qualifieddatanameformat1(&mut self, _ctx: &QualifiedDataNameFormat1Context<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_qualifieddatanameformat1(&mut self, _ctx: &QualifiedDataNameFormat1Context<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_qualifieddatanameformat2(&mut self, _ctx: &QualifiedDataNameFormat2Context<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_qualifieddatanameformat2(&mut self, _ctx: &QualifiedDataNameFormat2Context<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_qualifieddatanameformat3(&mut self, _ctx: &QualifiedDataNameFormat3Context<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_qualifieddatanameformat3(&mut self, _ctx: &QualifiedDataNameFormat3Context<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_qualifieddatanameformat4(&mut self, _ctx: &QualifiedDataNameFormat4Context<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_qualifieddatanameformat4(&mut self, _ctx: &QualifiedDataNameFormat4Context<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_qualifiedindata(&mut self, _ctx: &QualifiedInDataContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_qualifiedindata(&mut self, _ctx: &QualifiedInDataContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_indata(&mut self, _ctx: &InDataContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_indata(&mut self, _ctx: &InDataContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_infile(&mut self, _ctx: &InFileContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_infile(&mut self, _ctx: &InFileContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_inmnemonic(&mut self, _ctx: &InMnemonicContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_inmnemonic(&mut self, _ctx: &InMnemonicContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_insection(&mut self, _ctx: &InSectionContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_insection(&mut self, _ctx: &InSectionContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_inlibrary(&mut self, _ctx: &InLibraryContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_inlibrary(&mut self, _ctx: &InLibraryContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_intable(&mut self, _ctx: &InTableContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_intable(&mut self, _ctx: &InTableContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_alphabetname(&mut self, _ctx: &AlphabetNameContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_alphabetname(&mut self, _ctx: &AlphabetNameContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_assignmentname(&mut self, _ctx: &AssignmentNameContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_assignmentname(&mut self, _ctx: &AssignmentNameContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_basisname(&mut self, _ctx: &BasisNameContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_basisname(&mut self, _ctx: &BasisNameContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_cdname(&mut self, _ctx: &CdNameContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_cdname(&mut self, _ctx: &CdNameContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_classname(&mut self, _ctx: &ClassNameContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_classname(&mut self, _ctx: &ClassNameContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_computername(&mut self, _ctx: &ComputerNameContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_computername(&mut self, _ctx: &ComputerNameContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_conditionname(&mut self, _ctx: &ConditionNameContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_conditionname(&mut self, _ctx: &ConditionNameContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_dataname(&mut self, _ctx: &DataNameContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_dataname(&mut self, _ctx: &DataNameContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_datadescname(&mut self, _ctx: &DataDescNameContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_datadescname(&mut self, _ctx: &DataDescNameContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_environmentname(&mut self, _ctx: &EnvironmentNameContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_environmentname(&mut self, _ctx: &EnvironmentNameContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_filename(&mut self, _ctx: &FileNameContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_filename(&mut self, _ctx: &FileNameContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_functionname(&mut self, _ctx: &FunctionNameContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_functionname(&mut self, _ctx: &FunctionNameContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_indexname(&mut self, _ctx: &IndexNameContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_indexname(&mut self, _ctx: &IndexNameContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_languagename(&mut self, _ctx: &LanguageNameContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_languagename(&mut self, _ctx: &LanguageNameContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_libraryname(&mut self, _ctx: &LibraryNameContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_libraryname(&mut self, _ctx: &LibraryNameContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_localname(&mut self, _ctx: &LocalNameContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_localname(&mut self, _ctx: &LocalNameContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_mnemonicname(&mut self, _ctx: &MnemonicNameContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_mnemonicname(&mut self, _ctx: &MnemonicNameContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_paragraphname(&mut self, _ctx: &ParagraphNameContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_paragraphname(&mut self, _ctx: &ParagraphNameContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_procedurename(&mut self, _ctx: &ProcedureNameContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_procedurename(&mut self, _ctx: &ProcedureNameContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_programname(&mut self, _ctx: &ProgramNameContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_programname(&mut self, _ctx: &ProgramNameContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_recordname(&mut self, _ctx: &RecordNameContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_recordname(&mut self, _ctx: &RecordNameContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_reportname(&mut self, _ctx: &ReportNameContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_reportname(&mut self, _ctx: &ReportNameContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_routinename(&mut self, _ctx: &RoutineNameContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_routinename(&mut self, _ctx: &RoutineNameContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_screenname(&mut self, _ctx: &ScreenNameContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_screenname(&mut self, _ctx: &ScreenNameContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_sectionname(&mut self, _ctx: &SectionNameContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_sectionname(&mut self, _ctx: &SectionNameContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_systemname(&mut self, _ctx: &SystemNameContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_systemname(&mut self, _ctx: &SystemNameContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_symboliccharacter(&mut self, _ctx: &SymbolicCharacterContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_symboliccharacter(&mut self, _ctx: &SymbolicCharacterContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_textname(&mut self, _ctx: &TextNameContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_textname(&mut self, _ctx: &TextNameContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_cobolword(&mut self, _ctx: &CobolWordContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_cobolword(&mut self, _ctx: &CobolWordContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_literal(&mut self, _ctx: &LiteralContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_literal(&mut self, _ctx: &LiteralContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_booleanliteral(&mut self, _ctx: &BooleanLiteralContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_booleanliteral(&mut self, _ctx: &BooleanLiteralContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_numericliteral(&mut self, _ctx: &NumericLiteralContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_numericliteral(&mut self, _ctx: &NumericLiteralContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_integerliteral(&mut self, _ctx: &IntegerLiteralContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_integerliteral(&mut self, _ctx: &IntegerLiteralContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_cicsdfhrespliteral(&mut self, _ctx: &CicsDfhRespLiteralContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_cicsdfhrespliteral(&mut self, _ctx: &CicsDfhRespLiteralContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_cicsdfhvalueliteral(&mut self, _ctx: &CicsDfhValueLiteralContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_cicsdfhvalueliteral(&mut self, _ctx: &CicsDfhValueLiteralContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_figurativeconstant(&mut self, _ctx: &FigurativeConstantContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_figurativeconstant(&mut self, _ctx: &FigurativeConstantContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_specialregister(&mut self, _ctx: &SpecialRegisterContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_specialregister(&mut self, _ctx: &SpecialRegisterContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_commententry(&mut self, _ctx: &CommentEntryContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  CobolBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_commententry(&mut self, _ctx: &CommentEntryContext<'input>) {}


}