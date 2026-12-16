use super::{
    clean_context_text,
    expr::{collect_expr_calls, ExprCallsAsg},
    SourceLocation,
};
use crate::{
    grammar::cobolparser::{
        AcceptStatementContextAttrs, AddCorrespondingStatementContextAttrs,
        AddStatementContextAttrs, AddToGivingStatementContextAttrs, AddToStatementContextAttrs,
        AtEndPhraseContextAttrs, CallByContentPhraseContextAttrs,
        CallByReferencePhraseContextAttrs, CallByValuePhraseContextAttrs,
        CallGivingPhraseContextAttrs, CallStatementContextAttrs, CallUsingParameterContextAttrs,
        CallUsingPhraseContextAttrs, ComputeStatementContextAttrs, ComputeStoreContextAttrs,
        DeleteStatementContextAttrs, DisplayStatementContextAttrs,
        DivideByGivingStatementContextAttrs, DivideGivingContextAttrs, DivideGivingPhraseContext,
        DivideGivingPhraseContextAttrs, DivideIntoContextAttrs,
        DivideIntoGivingStatementContextAttrs, DivideIntoStatementContextAttrs,
        DivideStatementContextAttrs, EntryStatementContextAttrs, EvaluateStatementContextAttrs,
        EvaluateWhenOtherContextAttrs, EvaluateWhenPhraseContextAttrs,
        ExecCicsStatementContextAttrs, ExecSqlStatementContextAttrs, ExitStatementContextAttrs,
        GoToStatementContextAttrs, GoToStatementSimpleContextAttrs, IdentifierContext,
        IfElseContextAttrs, IfStatementContextAttrs, IfThenContextAttrs,
        InitializeStatementContextAttrs, InspectForContextAttrs, InspectStatementContextAttrs,
        InspectTallyingPhraseContextAttrs, InspectTallyingReplacingPhraseContextAttrs,
        InvalidKeyPhraseContextAttrs, LiteralContext, MoveCorrespondingToStatementContextAttrs,
        MoveStatementContextAttrs, MoveToSendingAreaContextAttrs, MoveToStatementContextAttrs,
        MultiplyGivingContextAttrs, MultiplyGivingResultContextAttrs, MultiplyRegularContextAttrs,
        MultiplyRegularOperandContextAttrs, MultiplyStatementContextAttrs,
        NotAtEndPhraseContextAttrs, NotInvalidKeyPhraseContextAttrs,
        NotOnExceptionClauseContextAttrs, NotOnOverflowPhraseContextAttrs,
        NotOnSizeErrorPhraseContextAttrs, OnExceptionClauseContextAttrs,
        OnOverflowPhraseContextAttrs, OnSizeErrorPhraseContextAttrs,
        OpenExtendStatementContextAttrs, OpenIOStatementContextAttrs, OpenInputContextAttrs,
        OpenInputStatementContextAttrs, OpenOutputContextAttrs, OpenOutputStatementContextAttrs,
        OpenStatementContextAttrs, PerformInlineStatementContextAttrs,
        PerformProcedureStatementContextAttrs, PerformStatementContextAttrs, PerformTypeContext,
        PerformTypeContextAttrs, ReadIntoContextAttrs, ReadKeyContextAttrs,
        ReadStatementContextAttrs, ReceiveIntoStatementContextAttrs, ReceiveNoDataContextAttrs,
        ReceiveStatementContextAttrs, ReceiveWithDataContextAttrs, RewriteFromContextAttrs,
        RewriteStatementContextAttrs, SearchStatementContextAttrs, SearchWhenContextAttrs,
        SetStatementContextAttrs, SetToStatementContextAttrs, SetUpDownByStatementContextAttrs,
        StartStatementContextAttrs, StatementContext, StatementContextAttrs,
        StopStatementContextAttrs, StringIntoPhraseContextAttrs, StringSendingPhraseContextAttrs,
        StringStatementContextAttrs, StringWithPointerPhraseContextAttrs,
        SubtractCorrespondingStatementContextAttrs, SubtractFromGivingStatementContextAttrs,
        SubtractFromStatementContextAttrs, SubtractGivingContextAttrs, SubtractMinuendContextAttrs,
        SubtractMinuendCorrespondingContextAttrs, SubtractStatementContextAttrs,
        UnstringCountInContextAttrs, UnstringDelimiterInContextAttrs, UnstringIntoContextAttrs,
        UnstringIntoPhraseContextAttrs, UnstringSendingPhraseContextAttrs,
        UnstringStatementContextAttrs, UnstringTallyingPhraseContextAttrs,
        UnstringWithPointerPhraseContextAttrs, WriteFromPhraseContextAttrs,
        WriteStatementContextAttrs,
    },
    preprocessor::SourceMap,
};
use antlr4rust::tree::{ParseTree, Tree};

#[derive(Clone, Debug)]
pub struct WhenBranchAsg {
    pub conditions: Vec<String>,
    pub statements: Vec<StatementAsg>,
}

#[derive(Clone, Debug)]
pub struct SearchWhenBranchAsg {
    pub condition: Option<String>,
    pub statements: Vec<StatementAsg>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallArgAsg {
    pub name: String,
    pub mode: String,
    pub calls: ExprCallsAsg,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LiteralTrimMode {
    #[default]
    Trim,
    KeepRaw,
    KeepBoth,
}

#[derive(Clone, Debug, Default)]
pub struct TypedRoleExpr {
    pub calls: ExprCallsAsg,
    pub extract_literals: bool,
    pub include_function_literals: bool,
    pub include_function_calls: bool,
    pub include_subscript_literals: bool,
    pub literal_trim: LiteralTrimMode,
    pub is_also_source: bool,
    pub include_cond88: bool,
}

impl TypedRoleExpr {
    pub fn source<'input, C>(ctx: &C, code: &str) -> Self
    where
        C: crate::grammar::cobolparser::CobolParserContext<'input> + ?Sized,
    {
        Self {
            calls: collect_expr_calls(ctx, code),
            extract_literals: true,
            include_function_literals: false,
            include_function_calls: false,
            include_subscript_literals: false,
            literal_trim: LiteralTrimMode::Trim,
            is_also_source: false,
            include_cond88: true,
        }
    }

    pub fn source_no_lits<'input, C>(ctx: &C, code: &str) -> Self
    where
        C: crate::grammar::cobolparser::CobolParserContext<'input> + ?Sized,
    {
        Self {
            extract_literals: false,
            ..Self::source(ctx, code)
        }
    }

    pub fn condition<'input, C>(ctx: &C, code: &str) -> Self
    where
        C: crate::grammar::cobolparser::CobolParserContext<'input> + ?Sized,
    {
        Self {
            calls: collect_expr_calls(ctx, code),
            extract_literals: true,
            include_function_literals: true,
            include_function_calls: true,
            include_subscript_literals: true,
            literal_trim: LiteralTrimMode::KeepBoth,
            is_also_source: false,
            include_cond88: true,
        }
    }

    pub fn target<'input, C>(ctx: &C, code: &str) -> Self
    where
        C: crate::grammar::cobolparser::CobolParserContext<'input> + ?Sized,
    {
        Self {
            calls: collect_expr_calls(ctx, code),
            extract_literals: false,
            include_function_literals: false,
            include_function_calls: false,
            include_subscript_literals: false,
            literal_trim: LiteralTrimMode::Trim,
            is_also_source: false,
            include_cond88: true,
        }
    }

    pub fn target_also_source<'input, C>(ctx: &C, code: &str) -> Self
    where
        C: crate::grammar::cobolparser::CobolParserContext<'input> + ?Sized,
    {
        Self {
            is_also_source: true,
            ..Self::target(ctx, code)
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OpenMode {
    Input,
    Output,
    InputOutput,
    Extend,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StopKind {
    Run,
    Literal,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExitKind {
    Plain,
    Program,
    Other,
}

#[derive(Clone, Debug, Default)]
pub struct StatementDetails {
    pub open_files: Vec<(OpenMode, String)>,
    pub stop_kind: Option<StopKind>,
    pub exit_kind: Option<ExitKind>,
    pub cics_commands: Vec<String>,
    pub operation: Option<String>,
    pub target: Option<String>,
    pub thru: Option<String>,
    pub perform_call_text: Option<String>,
    pub depending_on: Option<String>,
    pub from_expr: Option<String>,
    pub to_targets: Vec<String>,
    pub operands: Vec<String>,
    pub targets: Vec<String>,
    pub condition: Option<String>,
    pub perform_type: Option<String>,
    pub times_expr: Option<String>,
    pub until_condition: Option<String>,
    pub varying_expr: Option<String>,
    pub is_giving: bool,
    pub remainder: Option<String>,
    pub expression: Option<String>,
    pub into: Option<String>,
    pub key: Option<String>,
    pub file: Option<String>,
    pub record: Option<String>,
    pub program: Option<String>,
    pub giving: Option<String>,
    pub using_parameters: Vec<String>,
    pub call_args: Vec<CallArgAsg>,
    pub source_exprs: Vec<TypedRoleExpr>,
    pub target_exprs: Vec<TypedRoleExpr>,
    pub is_inline: bool,
    pub is_corresponding: bool,
    pub corresponding_text: Option<String>,
    pub subsystem: Option<String>,
    pub raw_payload: Option<String>,
    pub then_statements: Vec<StatementAsg>,
    pub else_statements: Vec<StatementAsg>,
    pub nested_statements: Vec<StatementAsg>,
    pub when_branches: Vec<WhenBranchAsg>,
    pub search_when_branches: Vec<SearchWhenBranchAsg>,
    pub when_other_statements: Vec<StatementAsg>,
    pub invalid_key_statements: Vec<StatementAsg>,
    pub not_invalid_key_statements: Vec<StatementAsg>,
    pub on_exception_statements: Vec<StatementAsg>,
    pub not_on_exception_statements: Vec<StatementAsg>,
    pub at_end_statements: Vec<StatementAsg>,
    pub not_at_end_statements: Vec<StatementAsg>,
    pub on_size_error_statements: Vec<StatementAsg>,
    pub not_on_size_error_statements: Vec<StatementAsg>,
    pub on_overflow_statements: Vec<StatementAsg>,
    pub not_on_overflow_statements: Vec<StatementAsg>,
    pub aux_nested_statements: Vec<StatementAsg>,
    pub expr_calls: ExprCallsAsg,
}

#[derive(Clone, Debug)]
pub struct StatementAsg {
    pub stmt_type: String,
    pub raw_text: String,
    pub location: SourceLocation,
    pub details: StatementDetails,
}

macro_rules! lower_key_phrases {
    ($stmt:expr, $details:expr, $code:expr, $source_map:expr) => {
        if let Some(p) = $stmt.invalidKeyPhrase() {
            $details.invalid_key_statements =
                lower_statements(&p.statement_all(), $code, $source_map);
        }
        if let Some(p) = $stmt.notInvalidKeyPhrase() {
            $details.not_invalid_key_statements =
                lower_statements(&p.statement_all(), $code, $source_map);
        }
    };
}

macro_rules! lower_at_end_phrases {
    ($stmt:expr, $details:expr, $code:expr, $source_map:expr) => {
        if let Some(p) = $stmt.atEndPhrase() {
            $details.at_end_statements = lower_statements(&p.statement_all(), $code, $source_map);
        }
        if let Some(p) = $stmt.notAtEndPhrase() {
            $details.not_at_end_statements =
                lower_statements(&p.statement_all(), $code, $source_map);
        }
    };
}

macro_rules! lower_size_error_phrases {
    ($stmt:expr, $details:expr, $code:expr, $source_map:expr) => {
        if let Some(p) = $stmt.onSizeErrorPhrase() {
            $details.on_size_error_statements =
                lower_statements(&p.statement_all(), $code, $source_map);
        }
        if let Some(p) = $stmt.notOnSizeErrorPhrase() {
            $details.not_on_size_error_statements =
                lower_statements(&p.statement_all(), $code, $source_map);
        }
    };
}

macro_rules! lower_overflow_phrases {
    ($stmt:expr, $details:expr, $code:expr, $source_map:expr) => {
        if let Some(p) = $stmt.onOverflowPhrase() {
            $details.on_overflow_statements =
                lower_statements(&p.statement_all(), $code, $source_map);
        }
        if let Some(p) = $stmt.notOnOverflowPhrase() {
            $details.not_on_overflow_statements =
                lower_statements(&p.statement_all(), $code, $source_map);
        }
    };
}

pub fn lower_statement<'input>(
    ctx: &StatementContext<'input>,
    code: &str,
    source_map: &SourceMap,
) -> Option<StatementAsg> {
    let location = SourceLocation::from_ctx(ctx, source_map);
    let raw_text = clean_context_text(ctx, code);
    let mut details = StatementDetails {
        expr_calls: collect_expr_calls(ctx, code),
        ..Default::default()
    };

    let stmt_type = if let Some(mv) = ctx.moveStatement() {
        if let Some(mto) = mv.moveToStatement() {
            if let Some(send) = mto.moveToSendingArea() {
                details.from_expr = Some(clean_context_text(&*send, code));
                let mut src = TypedRoleExpr::source(&*send, code);
                if send.identifier().is_some() {
                    src.extract_literals = false;
                }
                details.source_exprs.push(src);
            }
            for id in mto.identifier_all() {
                details.to_targets.push(clean_context_text(&*id, code));
                details.target_exprs.push(TypedRoleExpr::target(&*id, code));
            }
        } else if let Some(mc) = mv.moveCorrespondingToStatement() {
            details.is_corresponding = true;
            details.corresponding_text = Some(clean_context_text(&*mc, code));
            if let Some(send) = mc.moveCorrespondingToSendingArea() {
                details.from_expr = Some(clean_context_text(&*send, code));
                details
                    .source_exprs
                    .push(TypedRoleExpr::source(&*send, code));
            }
            for id in mc.identifier_all() {
                details.to_targets.push(clean_context_text(&*id, code));
                details.target_exprs.push(TypedRoleExpr::target(&*id, code));
            }
        }
        "MOVE"
    } else if let Some(perf) = ctx.performStatement() {
        if let Some(proc) = perf.performProcedureStatement() {
            let names: Vec<String> = proc
                .procedureName_all()
                .into_iter()
                .map(|p| p.get_text())
                .collect();
            if let Some(first) = names.first() {
                details.target = Some(first.clone());
            }
            if names.len() > 1 {
                details.thru = names.last().cloned();
                details.perform_call_text = Some(proc.get_text());
            }
            if let Some(pt) = proc.performType() {
                apply_perform_type(&pt, code, &mut details);
            }
        } else if let Some(inline) = perf.performInlineStatement() {
            details.is_inline = true;
            if let Some(pt) = inline.performType() {
                apply_perform_type(&pt, code, &mut details);
            }
            details.nested_statements = inline
                .statement_all()
                .into_iter()
                .filter_map(|s| lower_statement(&s, code, source_map))
                .collect();
        }
        "PERFORM"
    } else if let Some(ifs) = ctx.ifStatement() {
        if let Some(cond) = ifs.condition() {
            details.condition = Some(clean_context_text(&*cond, code));
            details
                .source_exprs
                .push(TypedRoleExpr::condition(&*cond, code));
        }
        if let Some(then_ctx) = ifs.ifThen() {
            details.then_statements = then_ctx
                .statement_all()
                .into_iter()
                .filter_map(|s| lower_statement(&s, code, source_map))
                .collect();
        }
        if let Some(else_ctx) = ifs.ifElse() {
            details.else_statements = else_ctx
                .statement_all()
                .into_iter()
                .filter_map(|s| lower_statement(&s, code, source_map))
                .collect();
        }
        "IF"
    } else if let Some(eval) = ctx.evaluateStatement() {
        let mut subjects = Vec::new();
        if let Some(sel) = eval.evaluateSelect() {
            subjects.push(clean_context_text(&*sel, code));
            details
                .source_exprs
                .push(TypedRoleExpr::source(&*sel, code));
        }
        for also in eval.evaluateAlsoSelect_all() {
            subjects.push(clean_context_text(&*also, code));
            details
                .source_exprs
                .push(TypedRoleExpr::source(&*also, code));
        }
        details.operands = subjects;
        for wp in eval.evaluateWhenPhrase_all() {
            let mut conditions = Vec::new();
            for w in wp.evaluateWhen_all() {
                conditions.push(clean_context_text(&*w, code));
                details
                    .source_exprs
                    .push(TypedRoleExpr::condition(&*w, code));
            }
            let statements = wp
                .statement_all()
                .into_iter()
                .filter_map(|s| lower_statement(&s, code, source_map))
                .collect();
            details.when_branches.push(WhenBranchAsg {
                conditions,
                statements,
            });
        }
        if let Some(wo) = eval.evaluateWhenOther() {
            details.when_other_statements = wo
                .statement_all()
                .into_iter()
                .filter_map(|s| lower_statement(&s, code, source_map))
                .collect();
        }
        "EVALUATE"
    } else if let Some(call) = ctx.callStatement() {
        if let Some(lit) = call.literal() {
            details.program = Some(clean_context_text(&*lit, code));
        } else if let Some(id) = call.identifier() {
            details.program = Some(clean_context_text(&*id, code));
            details
                .source_exprs
                .push(TypedRoleExpr::source_no_lits(&*id, code));
        }
        if let Some(using_p) = call.callUsingPhrase() {
            for param in using_p.callUsingParameter_all() {
                details
                    .using_parameters
                    .push(clean_context_text(&*param, code));
                if let Some(br) = param.callByReferencePhrase() {
                    for item in br.callByReference_all() {
                        details.call_args.push(CallArgAsg {
                            name: clean_context_text(&*item, code),
                            mode: "BY_REFERENCE".to_owned(),
                            calls: collect_expr_calls(&*item, code),
                        });
                    }
                } else if let Some(bc) = param.callByContentPhrase() {
                    for item in bc.callByContent_all() {
                        details.call_args.push(CallArgAsg {
                            name: clean_context_text(&*item, code),
                            mode: "BY_CONTENT".to_owned(),
                            calls: collect_expr_calls(&*item, code),
                        });
                    }
                } else if let Some(bv) = param.callByValuePhrase() {
                    for item in bv.callByValue_all() {
                        details.call_args.push(CallArgAsg {
                            name: clean_context_text(&*item, code),
                            mode: "BY_VALUE".to_owned(),
                            calls: collect_expr_calls(&*item, code),
                        });
                    }
                } else {
                    details.call_args.push(CallArgAsg {
                        name: clean_context_text(&*param, code),
                        mode: "BY_REFERENCE".to_owned(),
                        calls: collect_expr_calls(&*param, code),
                    });
                }
            }
        }
        if let Some(giv) = call.callGivingPhrase() {
            let giving_text = giv
                .identifier()
                .map(|id| clean_context_text(&*id, code))
                .unwrap_or_else(|| clean_context_text(&*giv, code));
            details
                .target_exprs
                .push(TypedRoleExpr::target(&*giv, code));
            details.giving = Some(giving_text);
        }
        if let Some(p) = call.onOverflowPhrase() {
            details.on_overflow_statements = lower_statements(&p.statement_all(), code, source_map);
        }
        if let Some(on_ex) = call.onExceptionClause() {
            details.on_exception_statements = on_ex
                .statement_all()
                .into_iter()
                .filter_map(|s| lower_statement(&s, code, source_map))
                .collect();
        }
        if let Some(not_ex) = call.notOnExceptionClause() {
            details.not_on_exception_statements = not_ex
                .statement_all()
                .into_iter()
                .filter_map(|s| lower_statement(&s, code, source_map))
                .collect();
        }
        "CALL"
    } else if let Some(gt) = ctx.goToStatement() {
        details.operation = Some("GO_TO".to_owned());
        if let Some(simple) = gt.goToStatementSimple() {
            if let Some(p) = simple.procedureName() {
                details.target = Some(p.get_text());
            }
        } else if let Some(dep) = gt.goToDependingOnStatement() {
            details.depending_on = Some(clean_context_text(&*dep, code));
            details
                .source_exprs
                .push(TypedRoleExpr::source_no_lits(&*dep, code));
        }
        "GO_TO"
    } else if let Some(disp) = ctx.displayStatement() {
        for op in disp.displayOperand_all() {
            details.operands.push(clean_context_text(&*op, code));
            details.source_exprs.push(TypedRoleExpr::source(&*op, code));
        }
        "DISPLAY"
    } else if let Some(acc) = ctx.acceptStatement() {
        details.operation = Some("ACCEPT".to_owned());
        details.expression = Some(raw_text.clone());
        if let Some(id) = acc.identifier() {
            details.targets.push(clean_context_text(&*id, code));
            details.target_exprs.push(TypedRoleExpr::target(&*id, code));
        }
        "ACCEPT"
    } else if let Some(init) = ctx.initializeStatement() {
        for id in init.identifier_all() {
            details.targets.push(clean_context_text(&*id, code));
            details.target_exprs.push(TypedRoleExpr::target(&*id, code));
        }
        "INITIALIZE"
    } else if let Some(comp) = ctx.computeStatement() {
        for st in comp.computeStore_all() {
            if let Some(id) = st.identifier() {
                details.targets.push(clean_context_text(&*id, code));
                details.target_exprs.push(TypedRoleExpr::target(&*id, code));
            }
        }
        if let Some(expr) = comp.arithmeticExpression() {
            details.expression = Some(clean_context_text(&*expr, code));
            details
                .source_exprs
                .push(TypedRoleExpr::source(&*expr, code));
        }
        lower_size_error_phrases!(comp, details, code, source_map);
        "COMPUTE"
    } else if let Some(add) = ctx.addStatement() {
        details.operation = Some("ADD".to_owned());
        details.expression = Some(clean_context_text(&*add, code));
        if let Some(add_to) = add.addToStatement() {
            for f in add_to.addFrom_all() {
                details.operands.push(clean_context_text(&*f, code));
                details.source_exprs.push(TypedRoleExpr::source(&*f, code));
            }
            for t in add_to.addTo_all() {
                details.targets.push(clean_context_text(&*t, code));
                details
                    .target_exprs
                    .push(TypedRoleExpr::target_also_source(&*t, code));
            }
        } else if let Some(add_giving) = add.addToGivingStatement() {
            details.is_giving = true;
            for f in add_giving.addFrom_all() {
                details.operands.push(clean_context_text(&*f, code));
                details.source_exprs.push(TypedRoleExpr::source(&*f, code));
            }
            for tg in add_giving.addToGiving_all() {
                details.operands.push(clean_context_text(&*tg, code));
                details.source_exprs.push(TypedRoleExpr::source(&*tg, code));
            }
            for g in add_giving.addGiving_all() {
                details.targets.push(clean_context_text(&*g, code));
                details.target_exprs.push(TypedRoleExpr::target(&*g, code));
            }
        } else if let Some(add_corr) = add.addCorrespondingStatement() {
            details.is_corresponding = true;
            if let Some(from_id) = add_corr.identifier() {
                details.operands.push(clean_context_text(&*from_id, code));
                details
                    .source_exprs
                    .push(TypedRoleExpr::source(&*from_id, code));
            }
            if let Some(to_id) = add_corr.addTo() {
                details.targets.push(clean_context_text(&*to_id, code));
                details
                    .target_exprs
                    .push(TypedRoleExpr::target_also_source(&*to_id, code));
            }
        }
        lower_size_error_phrases!(add, details, code, source_map);
        "ADD"
    } else if let Some(sub) = ctx.subtractStatement() {
        details.operation = Some("SUBTRACT".to_owned());
        details.expression = Some(raw_text.clone());
        if let Some(sf) = sub.subtractFromStatement() {
            for s in sf.subtractSubtrahend_all() {
                details.operands.push(clean_context_text(&*s, code));
                details.source_exprs.push(TypedRoleExpr::source(&*s, code));
            }
            for m in sf.subtractMinuend_all() {
                if let Some(id) = m.identifier() {
                    details.targets.push(clean_context_text(&*id, code));
                    details
                        .target_exprs
                        .push(TypedRoleExpr::target_also_source(&*id, code));
                }
            }
        } else if let Some(sfg) = sub.subtractFromGivingStatement() {
            details.is_giving = true;
            for s in sfg.subtractSubtrahend_all() {
                details.operands.push(clean_context_text(&*s, code));
                details.source_exprs.push(TypedRoleExpr::source(&*s, code));
            }
            if let Some(mg) = sfg.subtractMinuendGiving() {
                details.operands.push(clean_context_text(&*mg, code));
                details.source_exprs.push(TypedRoleExpr::source(&*mg, code));
            }
            for g in sfg.subtractGiving_all() {
                if let Some(id) = g.identifier() {
                    details.targets.push(clean_context_text(&*id, code));
                    details.target_exprs.push(TypedRoleExpr::target(&*id, code));
                }
            }
        } else if let Some(sc) = sub.subtractCorrespondingStatement() {
            details.is_corresponding = true;
            if let Some(q) = sc.qualifiedDataName() {
                details.operands.push(clean_context_text(&*q, code));
                details.source_exprs.push(TypedRoleExpr::source(&*q, code));
            }
            if let Some(mc) = sc.subtractMinuendCorresponding() {
                if let Some(q) = mc.qualifiedDataName() {
                    details.targets.push(clean_context_text(&*q, code));
                    details
                        .target_exprs
                        .push(TypedRoleExpr::target_also_source(&*q, code));
                }
            }
        }
        lower_size_error_phrases!(sub, details, code, source_map);
        "SUBTRACT"
    } else if let Some(mul) = ctx.multiplyStatement() {
        details.operation = Some("MULTIPLY".to_owned());
        details.expression = Some(raw_text.clone());
        if let Some(id) = mul.identifier() {
            details.operands.push(clean_context_text(&*id, code));
            details.source_exprs.push(TypedRoleExpr::source(&*id, code));
        } else if let Some(lit) = mul.literal() {
            details.operands.push(clean_context_text(&*lit, code));
            details
                .source_exprs
                .push(TypedRoleExpr::source(&*lit, code));
        }
        if let Some(mg) = mul.multiplyGiving() {
            details.is_giving = true;
            if let Some(op) = mg.multiplyGivingOperand() {
                details.operands.push(clean_context_text(&*op, code));
                details.source_exprs.push(TypedRoleExpr::source(&*op, code));
            }
            for res in mg.multiplyGivingResult_all() {
                if let Some(id) = res.identifier() {
                    details.targets.push(clean_context_text(&*id, code));
                    details.target_exprs.push(TypedRoleExpr::target(&*id, code));
                }
            }
        } else if let Some(mr) = mul.multiplyRegular() {
            for op in mr.multiplyRegularOperand_all() {
                if let Some(id) = op.identifier() {
                    details.targets.push(clean_context_text(&*id, code));
                    details
                        .target_exprs
                        .push(TypedRoleExpr::target_also_source(&*id, code));
                }
            }
        }
        lower_size_error_phrases!(mul, details, code, source_map);
        "MULTIPLY"
    } else if let Some(div) = ctx.divideStatement() {
        details.operation = Some("DIVIDE".to_owned());
        details.expression = Some(clean_context_text(&*div, code));
        if let Some(id) = div.identifier() {
            details.operands.push(clean_context_text(&*id, code));
            details.source_exprs.push(TypedRoleExpr::source(&*id, code));
        } else if let Some(lit) = div.literal() {
            details.operands.push(clean_context_text(&*lit, code));
            details
                .source_exprs
                .push(TypedRoleExpr::source(&*lit, code));
        }
        if let Some(sub) = div.divideIntoGivingStatement() {
            apply_divide_giving(
                sub.identifier().as_deref(),
                sub.literal().as_deref(),
                sub.divideGivingPhrase().as_deref(),
                code,
                &mut details,
            );
        } else if let Some(sub) = div.divideByGivingStatement() {
            apply_divide_giving(
                sub.identifier().as_deref(),
                sub.literal().as_deref(),
                sub.divideGivingPhrase().as_deref(),
                code,
                &mut details,
            );
        } else if let Some(sub) = div.divideIntoStatement() {
            for into in sub.divideInto_all() {
                if let Some(id) = into.identifier() {
                    details.targets.push(clean_context_text(&*id, code));
                    details
                        .target_exprs
                        .push(TypedRoleExpr::target_also_source(&*id, code));
                }
            }
        }
        if let Some(rem) = div.divideRemainder() {
            details.remainder = Some(clean_context_text(&*rem, code));
            details
                .target_exprs
                .push(TypedRoleExpr::target(&*rem, code));
        }
        lower_size_error_phrases!(div, details, code, source_map);
        "DIVIDE"
    } else if let Some(read) = ctx.readStatement() {
        details.operation = Some("READ".to_owned());
        if let Some(f) = read.fileName() {
            details.file = Some(clean_context_text(&*f, code));
        }
        if let Some(ri) = read.readInto() {
            if let Some(id) = ri.identifier() {
                details.into = Some(clean_context_text(&*id, code));
                details.target_exprs.push(TypedRoleExpr::target(&*id, code));
            }
        }
        if let Some(rk) = read.readKey() {
            if let Some(q) = rk.qualifiedDataName() {
                details.key = Some(clean_context_text(&*q, code));
                details
                    .source_exprs
                    .push(TypedRoleExpr::source_no_lits(&*q, code));
            }
        }
        lower_key_phrases!(read, details, code, source_map);
        lower_at_end_phrases!(read, details, code, source_map);
        "READ"
    } else if let Some(write) = ctx.writeStatement() {
        details.operation = Some("WRITE".to_owned());
        if let Some(rec) = write.recordName() {
            let rec_name = clean_context_text(&*rec, code);
            details
                .target_exprs
                .push(TypedRoleExpr::target(&*rec, code));
            details.record = Some(rec_name);
        }
        if let Some(wf) = write.writeFromPhrase() {
            if let Some(id) = wf.identifier() {
                details.from_expr = Some(clean_context_text(&*id, code));
                details
                    .source_exprs
                    .push(TypedRoleExpr::source_no_lits(&*id, code));
            } else if let Some(lit) = wf.literal() {
                details.from_expr = Some(clean_context_text(&*lit, code));
                details
                    .source_exprs
                    .push(TypedRoleExpr::source(&*lit, code));
            }
        }
        lower_key_phrases!(write, details, code, source_map);
        "WRITE"
    } else if let Some(rew) = ctx.rewriteStatement() {
        details.operation = Some("REWRITE".to_owned());
        details.expression = Some(raw_text.clone());
        if let Some(rec) = rew.recordName() {
            let rec_name = clean_context_text(&*rec, code);
            details
                .target_exprs
                .push(TypedRoleExpr::target(&*rec, code));
            details.record = Some(rec_name);
        }
        if let Some(rf) = rew.rewriteFrom() {
            if let Some(id) = rf.identifier() {
                details.from_expr = Some(clean_context_text(&*id, code));
                details
                    .source_exprs
                    .push(TypedRoleExpr::source_no_lits(&*id, code));
            }
        }
        lower_key_phrases!(rew, details, code, source_map);
        "REWRITE"
    } else if let Some(del) = ctx.deleteStatement() {
        details.operation = Some("DELETE".to_owned());
        details.expression = Some(raw_text.clone());
        if let Some(f) = del.fileName() {
            details.file = Some(f.get_text());
        }
        details
            .source_exprs
            .push(TypedRoleExpr::source_no_lits(&*del, code));
        lower_key_phrases!(del, details, code, source_map);
        "DELETE"
    } else if let Some(op) = ctx.openStatement() {
        details.operation = Some("OPEN".to_owned());
        for group in op.openInputStatement_all() {
            for file in group
                .openInput_all()
                .iter()
                .filter_map(|arg| arg.fileName())
            {
                details.open_files.push((OpenMode::Input, file.get_text()));
            }
        }
        for group in op.openOutputStatement_all() {
            for file in group
                .openOutput_all()
                .iter()
                .filter_map(|arg| arg.fileName())
            {
                details.open_files.push((OpenMode::Output, file.get_text()));
            }
        }
        for group in op.openIOStatement_all() {
            for file in group.fileName_all() {
                details
                    .open_files
                    .push((OpenMode::InputOutput, file.get_text()));
            }
        }
        for group in op.openExtendStatement_all() {
            for file in group.fileName_all() {
                details.open_files.push((OpenMode::Extend, file.get_text()));
            }
        }
        details.expression = Some(raw_text.clone());
        details
            .source_exprs
            .push(TypedRoleExpr::source_no_lits(&*op, code));
        "OPEN"
    } else if let Some(cl) = ctx.closeStatement() {
        details.operation = Some("CLOSE".to_owned());
        details.expression = Some(raw_text.clone());
        details
            .source_exprs
            .push(TypedRoleExpr::source_no_lits(&*cl, code));
        "CLOSE"
    } else if let Some(st) = ctx.startStatement() {
        details.operation = Some("START".to_owned());
        details.expression = Some(raw_text.clone());
        if let Some(f) = st.fileName() {
            details.file = Some(f.get_text());
        }
        details
            .source_exprs
            .push(TypedRoleExpr::source_no_lits(&*st, code));
        lower_key_phrases!(st, details, code, source_map);
        "START"
    } else if let Some(set) = ctx.setStatement() {
        details.operation = Some("SET".to_owned());
        details.expression = Some(raw_text.clone());
        let set_tos = set.setToStatement_all();
        if !set_tos.is_empty() {
            for st in set_tos {
                for to in st.setTo_all() {
                    details.targets.push(clean_context_text(&*to, code));
                    details.target_exprs.push(TypedRoleExpr::target(&*to, code));
                }
                for val in st.setToValue_all() {
                    details.operands.push(clean_context_text(&*val, code));
                    details
                        .source_exprs
                        .push(TypedRoleExpr::source(&*val, code));
                }
            }
        } else if let Some(sb) = set.setUpDownByStatement() {
            for to in sb.setTo_all() {
                details.targets.push(clean_context_text(&*to, code));
                let mut tgt = TypedRoleExpr::target_also_source(&*to, code);
                tgt.include_cond88 = false;
                details.target_exprs.push(tgt);
            }
            if let Some(bv) = sb.setByValue() {
                details.operands.push(clean_context_text(&*bv, code));
                details.source_exprs.push(TypedRoleExpr::source(&*bv, code));
            }
        }
        "SET"
    } else if let Some(str_stmt) = ctx.stringStatement() {
        details.operation = Some("STRING".to_owned());
        details.expression = Some(raw_text.clone());
        for sp in str_stmt.stringSendingPhrase_all() {
            for s in sp.stringSending_all() {
                details.operands.push(clean_context_text(&*s, code));
                details.source_exprs.push(TypedRoleExpr::source(&*s, code));
            }
            if let Some(delim) = sp.stringDelimitedByPhrase() {
                details.operands.push(clean_context_text(&*delim, code));
                let mut src = TypedRoleExpr::source(&*delim, code);
                src.literal_trim = LiteralTrimMode::KeepRaw;
                details.source_exprs.push(src);
            }
        }
        if let Some(into_p) = str_stmt.stringIntoPhrase() {
            if let Some(id) = into_p.identifier() {
                let into_text = clean_context_text(&*id, code);
                details.into = Some(into_text.clone());
                details.targets.push(into_text);
                details.target_exprs.push(TypedRoleExpr::target(&*id, code));
            }
        }
        if let Some(ptr) = str_stmt.stringWithPointerPhrase() {
            if let Some(q) = ptr.qualifiedDataName() {
                details.targets.push(clean_context_text(&*q, code));
                details.target_exprs.push(TypedRoleExpr::target(&*q, code));
            }
        }
        lower_overflow_phrases!(str_stmt, details, code, source_map);
        "STRING"
    } else if let Some(unstr) = ctx.unstringStatement() {
        details.operation = Some("UNSTRING".to_owned());
        details.expression = Some(raw_text.clone());
        if let Some(sp) = unstr.unstringSendingPhrase() {
            if let Some(id) = sp.identifier() {
                details.operands.push(clean_context_text(&*id, code));
                details.source_exprs.push(TypedRoleExpr::source(&*id, code));
            }
            if let Some(delim) = sp.unstringDelimitedByPhrase() {
                details.operands.push(clean_context_text(&*delim, code));
                let mut src = TypedRoleExpr::source(&*delim, code);
                src.literal_trim = LiteralTrimMode::KeepRaw;
                details.source_exprs.push(src);
            }
        }
        if let Some(into_p) = unstr.unstringIntoPhrase() {
            for target in into_p.unstringInto_all() {
                if let Some(id) = target.identifier() {
                    details.targets.push(clean_context_text(&*id, code));
                    details.target_exprs.push(TypedRoleExpr::target(&*id, code));
                }
                if let Some(delim_in) = target.unstringDelimiterIn() {
                    if let Some(id) = delim_in.identifier() {
                        details.target_exprs.push(TypedRoleExpr::target(&*id, code));
                    }
                }
                if let Some(cnt_in) = target.unstringCountIn() {
                    if let Some(id) = cnt_in.identifier() {
                        details.target_exprs.push(TypedRoleExpr::target(&*id, code));
                    }
                }
            }
        }
        if let Some(tp) = unstr.unstringTallyingPhrase() {
            if let Some(q) = tp.qualifiedDataName() {
                details.target_exprs.push(TypedRoleExpr::target(&*q, code));
            }
        }
        if let Some(ptr) = unstr.unstringWithPointerPhrase() {
            if let Some(q) = ptr.qualifiedDataName() {
                details.target_exprs.push(TypedRoleExpr::target(&*q, code));
            }
        }
        lower_overflow_phrases!(unstr, details, code, source_map);
        "UNSTRING"
    } else if let Some(ins) = ctx.inspectStatement() {
        details.operation = Some("INSPECT".to_owned());
        details.expression = Some(raw_text.clone());
        let mutates = ins.inspectReplacingPhrase().is_some()
            || ins.inspectConvertingPhrase().is_some()
            || ins.inspectTallyingReplacingPhrase().is_some();
        if let Some(id) = ins.identifier() {
            let text = clean_context_text(&*id, code);
            if mutates {
                details.targets.push(text);
                details
                    .target_exprs
                    .push(TypedRoleExpr::target_also_source(&*id, code));
            } else {
                details.operands.push(text);
                details.source_exprs.push(TypedRoleExpr::source(&*id, code));
            }
        }
        if let Some(tp) = ins.inspectTallyingPhrase() {
            for f in tp.inspectFor_all() {
                if let Some(id) = f.identifier() {
                    details.targets.push(clean_context_text(&*id, code));
                    details.target_exprs.push(TypedRoleExpr::target(&*id, code));
                }
                for al in f.inspectAllLeadings_all() {
                    details.operands.push(clean_context_text(&*al, code));
                    details.source_exprs.push(TypedRoleExpr::source(&*al, code));
                }
                for ch in f.inspectCharacters_all() {
                    details.operands.push(clean_context_text(&*ch, code));
                    details.source_exprs.push(TypedRoleExpr::source(&*ch, code));
                }
            }
        }
        if let Some(rp) = ins.inspectReplacingPhrase() {
            details.operands.push(clean_context_text(&*rp, code));
            details.source_exprs.push(TypedRoleExpr::source(&*rp, code));
        }
        if let Some(cp) = ins.inspectConvertingPhrase() {
            details.operands.push(clean_context_text(&*cp, code));
            details.source_exprs.push(TypedRoleExpr::source(&*cp, code));
        }
        if let Some(trp) = ins.inspectTallyingReplacingPhrase() {
            for f in trp.inspectFor_all() {
                if let Some(id) = f.identifier() {
                    details.targets.push(clean_context_text(&*id, code));
                    details.target_exprs.push(TypedRoleExpr::target(&*id, code));
                }
                for al in f.inspectAllLeadings_all() {
                    details.operands.push(clean_context_text(&*al, code));
                    details.source_exprs.push(TypedRoleExpr::source(&*al, code));
                }
                for ch in f.inspectCharacters_all() {
                    details.operands.push(clean_context_text(&*ch, code));
                    details.source_exprs.push(TypedRoleExpr::source(&*ch, code));
                }
            }
            for rp in trp.inspectReplacingPhrase_all() {
                details.operands.push(clean_context_text(&*rp, code));
                details.source_exprs.push(TypedRoleExpr::source(&*rp, code));
            }
        }
        "INSPECT"
    } else if let Some(search) = ctx.searchStatement() {
        details.operation = Some("SEARCH".to_owned());
        details.expression = Some(raw_text.clone());
        details
            .source_exprs
            .push(TypedRoleExpr::source_no_lits(&*search, code));
        if let Some(p) = search.atEndPhrase() {
            details.at_end_statements = p
                .statement_all()
                .into_iter()
                .filter_map(|s| lower_statement(&s, code, source_map))
                .collect();
        }
        for wp in search.searchWhen_all() {
            let condition = wp.condition().map(|c| {
                details
                    .source_exprs
                    .push(TypedRoleExpr::condition(&*c, code));
                clean_context_text(&*c, code)
            });
            let stmts = wp
                .statement_all()
                .into_iter()
                .filter_map(|s| lower_statement(&s, code, source_map))
                .collect();
            details.search_when_branches.push(SearchWhenBranchAsg {
                condition,
                statements: stmts,
            });
        }
        "SEARCH"
    } else if ctx.gobackStatement().is_some() {
        details.operation = Some("GOBACK".to_owned());
        "GOBACK"
    } else if let Some(stop) = ctx.stopStatement() {
        details.operation = Some("STOP".to_owned());
        details.expression = Some(raw_text.clone());
        details.stop_kind = Some(if stop.RUN().is_some() {
            StopKind::Run
        } else {
            StopKind::Literal
        });
        "STOP"
    } else if let Some(exit) = ctx.exitStatement() {
        details.operation = Some("EXIT".to_owned());
        details.exit_kind = Some(if exit.PROGRAM().is_some() {
            ExitKind::Program
        } else if exit.get_child_count() > 1 {
            ExitKind::Other
        } else {
            ExitKind::Plain
        });
        "EXIT"
    } else if ctx.continueStatement().is_some() {
        "CONTINUE"
    } else if let Some(entry) = ctx.entryStatement() {
        details.using_parameters = entry
            .identifier_all()
            .into_iter()
            .map(|id| clean_context_text(&*id, code))
            .collect();
        "ENTRY"
    } else if let Some(sql) = ctx.execSqlStatement() {
        details.subsystem = Some("SQL".to_owned());
        let lines: Vec<String> = sql
            .EXECSQLLINE_all()
            .into_iter()
            .map(|t| t.get_text())
            .collect();
        details.raw_payload = Some(clean_exec_payload(&lines, "*>EXECSQL"));
        "EXEC_SQL"
    } else if let Some(cics) = ctx.execCicsStatement() {
        details.subsystem = Some("CICS".to_owned());
        let lines: Vec<String> = cics
            .EXECCICSLINE_all()
            .into_iter()
            .map(|t| t.get_text())
            .collect();
        let payload = clean_exec_payload(&lines, "*>EXECCICS");
        details.cics_commands = extract_cics_commands(&payload);
        details.raw_payload = Some(payload);
        "EXEC_CICS"
    } else if ctx.execSqlImsStatement().is_some() {
        details.subsystem = Some("SQLIMS".to_owned());
        details.raw_payload = Some(raw_text.clone());
        "EXEC_SQLIMS"
    } else if ctx.alterStatement().is_some() {
        "ALTER"
    } else if ctx.cancelStatement().is_some() {
        "CANCEL"
    } else if ctx.disableStatement().is_some() {
        "DISABLE"
    } else if ctx.enableStatement().is_some() {
        "ENABLE"
    } else if ctx.exhibitStatement().is_some() {
        "EXHIBIT"
    } else if ctx.generateStatement().is_some() {
        "GENERATE"
    } else if ctx.initiateStatement().is_some() {
        "INITIATE"
    } else if ctx.mergeStatement().is_some() {
        "MERGE"
    } else if ctx.nextSentenceStatement().is_some() {
        "NEXT_SENTENCE"
    } else if ctx.purgeStatement().is_some() {
        "PURGE"
    } else if let Some(recv) = ctx.receiveStatement() {
        if let Some(into) = recv.receiveIntoStatement() {
            if let Some(nd) = into.receiveNoData() {
                details.aux_nested_statements.extend(lower_statements(
                    &nd.statement_all(),
                    code,
                    source_map,
                ));
            }
            if let Some(wd) = into.receiveWithData() {
                details.aux_nested_statements.extend(lower_statements(
                    &wd.statement_all(),
                    code,
                    source_map,
                ));
            }
        }
        "RECEIVE"
    } else if ctx.releaseStatement().is_some() {
        "RELEASE"
    } else if ctx.returnStatement().is_some() {
        "RETURN"
    } else if ctx.sendStatement().is_some() {
        "SEND"
    } else if ctx.sortStatement().is_some() {
        "SORT"
    } else if ctx.terminateStatement().is_some() {
        "TERMINATE"
    } else {
        "UNKNOWN"
    };

    Some(StatementAsg {
        stmt_type: stmt_type.to_owned(),
        raw_text,
        location,
        details,
    })
}

fn lower_statements(
    stmts: &[std::rc::Rc<StatementContext<'_>>],
    code: &str,
    source_map: &SourceMap,
) -> Vec<StatementAsg> {
    stmts
        .iter()
        .filter_map(|s| lower_statement(s, code, source_map))
        .collect()
}

fn apply_divide_giving(
    id: Option<&IdentifierContext<'_>>,
    lit: Option<&LiteralContext<'_>>,
    gp: Option<&DivideGivingPhraseContext<'_>>,
    code: &str,
    details: &mut StatementDetails,
) {
    details.is_giving = true;
    if let Some(id) = id {
        details.operands.push(clean_context_text(id, code));
        details.source_exprs.push(TypedRoleExpr::source(id, code));
    } else if let Some(lit) = lit {
        details.operands.push(clean_context_text(lit, code));
        details.source_exprs.push(TypedRoleExpr::source(lit, code));
    }
    if let Some(gp) = gp {
        for g in gp.divideGiving_all() {
            if let Some(gid) = g.identifier() {
                details.targets.push(clean_context_text(&*gid, code));
                details
                    .target_exprs
                    .push(TypedRoleExpr::target(&*gid, code));
            }
        }
    }
}

fn apply_perform_type(pt: &PerformTypeContext<'_>, code: &str, details: &mut StatementDetails) {
    if let Some(times) = pt.performTimes() {
        details.perform_type = Some("TIMES".to_owned());
        details.times_expr = Some(clean_context_text(&*times, code));
        details
            .source_exprs
            .push(TypedRoleExpr::source_no_lits(&*times, code));
    } else if let Some(until) = pt.performUntil() {
        details.perform_type = Some("UNTIL".to_owned());
        details.until_condition = Some(clean_context_text(&*until, code));
        let mut src = TypedRoleExpr::source(&*until, code);
        src.include_function_calls = true;
        src.include_function_literals = true;
        details.source_exprs.push(src);
    } else if let Some(varying) = pt.performVarying() {
        details.perform_type = Some("VARYING".to_owned());
        details.varying_expr = Some(clean_context_text(&*varying, code));
        let mut src = TypedRoleExpr::source_no_lits(&*varying, code);
        src.include_function_calls = true;
        details.source_exprs.push(src);
    }
}

fn clean_exec_payload(lines: &[String], tag: &str) -> String {
    lines
        .iter()
        .map(|line| line.replace(tag, "").replace('}', "").trim().to_owned())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn extract_cics_commands(payload: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let bytes = payload.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if bytes[i] == b'\'' || bytes[i] == b'"' {
            let quote = bytes[i];
            i += 1;
            while i < bytes.len() {
                if bytes[i] == quote {
                    i += 1;
                    if i < bytes.len() && bytes[i] == quote {
                        i += 1;
                        continue;
                    }
                    break;
                }
                i += 1;
            }
            continue;
        }
        let start = i;
        while i < bytes.len()
            && !bytes[i].is_ascii_whitespace()
            && bytes[i] != b'\''
            && bytes[i] != b'"'
        {
            i += 1;
        }
        tokens.push(&payload[start..i]);
    }

    let mut cmds = Vec::new();
    let mut at_start = true;
    let mut words = tokens.into_iter();
    while let Some(word) = words.next() {
        if at_start
            && word.eq_ignore_ascii_case("EXEC")
            && words.next().is_some_and(|w| w.eq_ignore_ascii_case("CICS"))
        {
            if let Some(cmd) = words.next() {
                cmds.push(cmd.to_ascii_uppercase());
            }
            at_start = false;
        } else if word.eq_ignore_ascii_case("END-EXEC") {
            at_start = true;
        }
    }
    cmds
}
