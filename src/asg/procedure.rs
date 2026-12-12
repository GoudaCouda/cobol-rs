use super::{
    clean_context_text,
    statement_asg::{lower_statement, StatementAsg},
    SourceLocation,
};
use crate::{
    grammar::cobolparser::{
        CompilationUnitContextAttrs, ParagraphContextAttrs, ParagraphsContextAttrs,
        ProcedureDeclarativeContextAttrs, ProcedureDeclarativesContextAttrs,
        ProcedureDivisionBodyContextAttrs, ProcedureDivisionByReferenceContextAttrs,
        ProcedureDivisionByReferencePhraseContextAttrs, ProcedureDivisionByValueContextAttrs,
        ProcedureDivisionByValuePhraseContextAttrs, ProcedureDivisionContext,
        ProcedureDivisionContextAttrs, ProcedureDivisionGivingClauseContextAttrs,
        ProcedureDivisionUsingClauseContextAttrs, ProcedureDivisionUsingParameterContextAttrs,
        ProcedureSectionContextAttrs, ProcedureSectionHeaderContextAttrs, ProgramUnitContextAttrs,
        SentenceContextAttrs, StartRuleContext, StartRuleContextAttrs,
    },
    preprocessor::SourceMap,
};
use antlr4rust::tree::ParseTree;

#[derive(Clone, Debug)]
pub struct UsingParamAsg {
    pub ordinal: usize,
    pub name: String,
    pub mode: &'static str,
}

#[derive(Clone, Debug)]
pub struct SectionAsg {
    pub name: String,
    pub location: SourceLocation,
    pub statements: Vec<StatementAsg>,
    pub paragraph_names: Vec<String>,
    #[allow(dead_code)]
    pub is_declarative: bool,
}

#[derive(Clone, Debug)]
pub struct ParagraphAsg {
    pub name: String,
    pub section_parent: Option<String>,
    pub location: SourceLocation,
    pub statements: Vec<StatementAsg>,
}

#[derive(Clone, Debug, Default)]
pub struct ProcedureDivisionAsg {
    pub using_parameters: Vec<UsingParamAsg>,
    pub giving_parameter: Option<String>,
    pub sections: Vec<SectionAsg>,
    pub paragraphs: Vec<ParagraphAsg>,
    pub top_level_statements: Vec<StatementAsg>,
}

impl ProcedureDivisionAsg {
    pub fn build_from_start<'input>(
        start: &StartRuleContext<'input>,
        code: &str,
        source_map: &SourceMap,
    ) -> Self {
        let mut asg = Self::default();
        let Some(cu) = start.compilationUnit() else {
            return asg;
        };
        let Some(pu) = cu.programUnit_all().into_iter().next() else {
            return asg;
        };
        let Some(pd) = pu.procedureDivision() else {
            return asg;
        };
        asg.visit_procedure_division(&pd, code, source_map);
        asg
    }

    fn visit_procedure_division<'input>(
        &mut self,
        pd: &ProcedureDivisionContext<'input>,
        code: &str,
        source_map: &SourceMap,
    ) {
        if let Some(using_clause) = pd.procedureDivisionUsingClause() {
            let mut ordinal = 0usize;
            for up in using_clause.procedureDivisionUsingParameter_all() {
                if let Some(by_ref) = up.procedureDivisionByReferencePhrase() {
                    for br in by_ref.procedureDivisionByReference_all() {
                        let name = br
                            .identifier()
                            .map(|id| clean_context_text(&*id, code))
                            .or_else(|| br.fileName().map(|f| f.get_text()))
                            .unwrap_or_else(|| clean_context_text(&*br, code));
                        self.using_parameters.push(UsingParamAsg {
                            ordinal,
                            name,
                            mode: "BY_REFERENCE",
                        });
                        ordinal += 1;
                    }
                } else if let Some(by_val) = up.procedureDivisionByValuePhrase() {
                    for bv in by_val.procedureDivisionByValue_all() {
                        let name = bv
                            .identifier()
                            .map(|id| clean_context_text(&*id, code))
                            .unwrap_or_else(|| clean_context_text(&*bv, code));
                        self.using_parameters.push(UsingParamAsg {
                            ordinal,
                            name,
                            mode: "BY_VALUE",
                        });
                        ordinal += 1;
                    }
                }
            }
        }

        if let Some(giving) = pd.procedureDivisionGivingClause() {
            self.giving_parameter = giving
                .dataName()
                .map(|d| d.get_text())
                .or_else(|| Some(clean_context_text(&*giving, code)));
        }

        let mut declarative_sections = Vec::new();
        if let Some(decls) = pd.procedureDeclaratives() {
            for decl in decls.procedureDeclarative_all() {
                let sec_name = "DECLARATIVES-SECTION".to_owned();
                let location = SourceLocation::from_ctx(&*decl, source_map);
                let mut para_names = Vec::new();
                if let Some(paras) = decl.paragraphs() {
                    for p in paras.paragraph_all() {
                        let p_name = p
                            .paragraphName()
                            .map(|n| n.get_text())
                            .unwrap_or_default();
                        let p_loc = SourceLocation::from_ctx(&*p, source_map);
                        let mut p_stmts = Vec::new();
                        for sent in p.sentence_all() {
                            for stmt in sent.statement_all() {
                                if let Some(mapped) = lower_statement(&stmt, code, source_map) {
                                    p_stmts.push(mapped);
                                }
                            }
                        }
                        para_names.push(p_name.clone());
                        self.paragraphs.push(ParagraphAsg {
                            name: p_name,
                            section_parent: Some(sec_name.clone()),
                            location: p_loc,
                            statements: p_stmts,
                        });
                    }
                }
                declarative_sections.push(SectionAsg {
                    name: sec_name,
                    location,
                    statements: Vec::new(),
                    paragraph_names: para_names,
                    is_declarative: true,
                });
            }
        }

        if let Some(body) = pd.procedureDivisionBody() {
            if let Some(paras) = body.paragraphs() {
                for sent in paras.sentence_all() {
                    for stmt in sent.statement_all() {
                        if let Some(mapped) = lower_statement(&stmt, code, source_map) {
                            self.top_level_statements.push(mapped);
                        }
                    }
                }
                for p in paras.paragraph_all() {
                    let p_name = p
                        .paragraphName()
                        .map(|n| n.get_text())
                        .unwrap_or_default();
                    let p_loc = SourceLocation::from_ctx(&*p, source_map);
                    let mut p_stmts = Vec::new();
                    for sent in p.sentence_all() {
                        for stmt in sent.statement_all() {
                            if let Some(mapped) = lower_statement(&stmt, code, source_map) {
                                p_stmts.push(mapped);
                            }
                        }
                    }
                    self.paragraphs.push(ParagraphAsg {
                        name: p_name,
                        section_parent: None,
                        location: p_loc,
                        statements: p_stmts,
                    });
                }
            }

            for sec in body.procedureSection_all() {
                let sec_name = sec
                    .procedureSectionHeader()
                    .and_then(|h| h.sectionName())
                    .map(|s| s.get_text())
                    .unwrap_or_default();
                let sec_loc = SourceLocation::from_ctx(&*sec, source_map);
                let mut sec_stmts = Vec::new();
                let mut para_names = Vec::new();

                if let Some(paras) = sec.paragraphs() {
                    for sent in paras.sentence_all() {
                        for stmt in sent.statement_all() {
                            if let Some(mapped) = lower_statement(&stmt, code, source_map) {
                                sec_stmts.push(mapped);
                            }
                        }
                    }
                    for p in paras.paragraph_all() {
                        let p_name = p
                            .paragraphName()
                            .map(|n| n.get_text())
                            .unwrap_or_default();
                        let p_loc = SourceLocation::from_ctx(&*p, source_map);
                        let mut p_stmts = Vec::new();
                        for sent in p.sentence_all() {
                            for stmt in sent.statement_all() {
                                if let Some(mapped) = lower_statement(&stmt, code, source_map) {
                                    p_stmts.push(mapped);
                                }
                            }
                        }
                        para_names.push(p_name.clone());
                        self.paragraphs.push(ParagraphAsg {
                            name: p_name,
                            section_parent: Some(sec_name.clone()),
                            location: p_loc,
                            statements: p_stmts,
                        });
                    }
                }

                self.sections.push(SectionAsg {
                    name: sec_name,
                    location: sec_loc,
                    statements: sec_stmts,
                    paragraph_names: para_names,
                    is_declarative: false,
                });
            }
        }

        self.sections.extend(declarative_sections);
    }
}
