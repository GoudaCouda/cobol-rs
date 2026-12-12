use super::{clean_context_text, SourceLocation};
use crate::{
    grammar::cobolparser::{
        AcceptStatementContextAttrs, AddCorrespondingStatementContextAttrs,
        AddStatementContextAttrs, AddToGivingStatementContextAttrs, AddToStatementContextAttrs,
        CallStatementContextAttrs, CallUsingPhraseContextAttrs,
        ComputeStatementContextAttrs, ComputeStoreContextAttrs, DeleteStatementContextAttrs,
        DisplayStatementContextAttrs, DivideByGivingStatementContextAttrs,
        DivideGivingContextAttrs, DivideGivingPhraseContextAttrs, DivideIntoContextAttrs,
        DivideIntoGivingStatementContextAttrs, DivideIntoStatementContextAttrs,
        DivideStatementContextAttrs, EntryStatementContextAttrs, EvaluateStatementContextAttrs,
        EvaluateWhenOtherContextAttrs, EvaluateWhenPhraseContextAttrs,
        ExecCicsStatementContextAttrs, ExecSqlStatementContextAttrs, GoToStatementContextAttrs,
        GoToStatementSimpleContextAttrs, IfElseContextAttrs, IfStatementContextAttrs,
        IfThenContextAttrs, InitializeStatementContextAttrs,
        MoveCorrespondingToStatementContextAttrs, MoveStatementContextAttrs,
        MoveToStatementContextAttrs, NotOnExceptionClauseContextAttrs,
        OnExceptionClauseContextAttrs, PerformInlineStatementContextAttrs,
        PerformProcedureStatementContextAttrs, PerformStatementContextAttrs,
        PerformTypeContext, PerformTypeContextAttrs, ReadStatementContextAttrs,
        RewriteStatementContextAttrs, SetStatementContextAttrs, SetToStatementContextAttrs,
        SetUpDownByStatementContextAttrs, StartStatementContextAttrs, StatementContext,
        StatementContextAttrs, StringIntoPhraseContextAttrs, StringSendingPhraseContextAttrs,
        StringStatementContextAttrs, StringWithPointerPhraseContextAttrs,
        UnstringIntoPhraseContextAttrs, UnstringSendingPhraseContextAttrs,
        UnstringStatementContextAttrs, WriteStatementContextAttrs,
    },
    preprocessor::SourceMap,
};
use antlr4rust::tree::ParseTree;

#[derive(Clone, Debug)]
pub struct WhenBranchAsg {
    pub conditions: Vec<String>,
    pub statements: Vec<StatementAsg>,
}

#[derive(Clone, Debug, Default)]
pub struct StatementDetails {
    pub operation: Option<String>,
    pub target: Option<String>,
    pub thru: Option<String>,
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
    pub file: Option<String>,
    pub program: Option<String>,
    pub giving: Option<String>,
    pub using_parameters: Vec<String>,
    pub is_inline: bool,
    pub is_corresponding: bool,
    pub corresponding_text: Option<String>,
    pub subsystem: Option<String>,
    pub raw_payload: Option<String>,
    pub then_statements: Vec<StatementAsg>,
    pub else_statements: Vec<StatementAsg>,
    pub nested_statements: Vec<StatementAsg>,
    pub when_branches: Vec<WhenBranchAsg>,
    pub when_other_statements: Vec<StatementAsg>,
    pub invalid_key_statements: Vec<StatementAsg>,
    pub not_invalid_key_statements: Vec<StatementAsg>,
    pub on_exception_statements: Vec<StatementAsg>,
    pub not_on_exception_statements: Vec<StatementAsg>,
    pub at_end_statements: Vec<StatementAsg>,
    pub not_at_end_statements: Vec<StatementAsg>,
}

#[derive(Clone, Debug)]
pub struct StatementAsg {
    pub stmt_type: String,
    pub raw_text: String,
    pub location: SourceLocation,
    pub details: StatementDetails,
}

pub fn lower_statement<'input>(
    ctx: &StatementContext<'input>,
    code: &str,
    source_map: &SourceMap,
) -> Option<StatementAsg> {
    let location = SourceLocation::from_ctx(ctx, source_map);
    let raw_text = clean_context_text(ctx, code);
    let mut details = StatementDetails::default();

    let stmt_type = if let Some(mv) = ctx.moveStatement() {
        if let Some(mto) = mv.moveToStatement() {
            if let Some(send) = mto.moveToSendingArea() {
                details.from_expr = Some(clean_context_text(&*send, code));
            }
            details.to_targets = mto
                .identifier_all()
                .into_iter()
                .map(|id| clean_context_text(&*id, code))
                .collect();
        } else if let Some(mc) = mv.moveCorrespondingToStatement() {
            details.is_corresponding = true;
            details.corresponding_text = Some(clean_context_text(&*mc, code));
            if let Some(send) = mc.moveCorrespondingToSendingArea() {
                details.from_expr = Some(clean_context_text(&*send, code));
            }
            details.to_targets = mc
                .identifier_all()
                .into_iter()
                .map(|id| clean_context_text(&*id, code))
                .collect();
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
        }
        for also in eval.evaluateAlsoSelect_all() {
            subjects.push(clean_context_text(&*also, code));
        }
        details.operands = subjects;
        for wp in eval.evaluateWhenPhrase_all() {
            let conditions = wp
                .evaluateWhen_all()
                .into_iter()
                .map(|w| clean_context_text(&*w, code))
                .collect();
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
        }
        if let Some(using_p) = call.callUsingPhrase() {
            details.using_parameters = using_p
                .callUsingParameter_all()
                .into_iter()
                .map(|p| clean_context_text(&*p, code))
                .collect();
        }
        if let Some(giv) = call.callGivingPhrase() {
            details.giving = Some(clean_context_text(&*giv, code));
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
        }
        "GO_TO"
    } else if let Some(disp) = ctx.displayStatement() {
        details.operands = disp
            .displayOperand_all()
            .into_iter()
            .map(|op| clean_context_text(&*op, code))
            .collect();
        "DISPLAY"
    } else if let Some(acc) = ctx.acceptStatement() {
        details.operation = Some("ACCEPT".to_owned());
        details.expression = Some(raw_text.clone());
        if let Some(id) = acc.identifier() {
            details.targets.push(clean_context_text(&*id, code));
        }
        "ACCEPT"
    } else if let Some(init) = ctx.initializeStatement() {
        details.targets = init
            .identifier_all()
            .into_iter()
            .map(|id| clean_context_text(&*id, code))
            .collect();
        "INITIALIZE"
    } else if let Some(comp) = ctx.computeStatement() {
        for st in comp.computeStore_all() {
            if let Some(id) = st.identifier() {
                details.targets.push(clean_context_text(&*id, code));
            }
        }
        if let Some(expr) = comp.arithmeticExpression() {
            details.expression = Some(clean_context_text(&*expr, code));
        }
        "COMPUTE"
    } else if let Some(add) = ctx.addStatement() {
        details.operation = Some("ADD".to_owned());
        details.expression = Some(clean_context_text(&*add, code));
        if let Some(add_to) = add.addToStatement() {
            for f in add_to.addFrom_all() {
                details.operands.push(clean_context_text(&*f, code));
            }
            for t in add_to.addTo_all() {
                details.targets.push(clean_context_text(&*t, code));
            }
        } else if let Some(add_giving) = add.addToGivingStatement() {
            details.is_giving = true;
            for f in add_giving.addFrom_all() {
                details.operands.push(clean_context_text(&*f, code));
            }
            for tg in add_giving.addToGiving_all() {
                details.operands.push(clean_context_text(&*tg, code));
            }
            for g in add_giving.addGiving_all() {
                details.targets.push(clean_context_text(&*g, code));
            }
        } else if let Some(add_corr) = add.addCorrespondingStatement() {
            details.is_corresponding = true;
            if let Some(from_id) = add_corr.identifier() {
                details.operands.push(clean_context_text(&*from_id, code));
            }
            if let Some(to_id) = add_corr.addTo() {
                details.targets.push(clean_context_text(&*to_id, code));
            }
        }
        "ADD"
    } else if ctx.subtractStatement().is_some() {
        details.operation = Some("SUBTRACT".to_owned());
        details.expression = Some(raw_text.clone());
        "SUBTRACT"
    } else if ctx.multiplyStatement().is_some() {
        details.operation = Some("MULTIPLY".to_owned());
        details.expression = Some(raw_text.clone());
        "MULTIPLY"
    } else if let Some(div) = ctx.divideStatement() {
        details.operation = Some("DIVIDE".to_owned());
        details.expression = Some(clean_context_text(&*div, code));
        if let Some(id) = div.identifier() {
            details.operands.push(clean_context_text(&*id, code));
        } else if let Some(lit) = div.literal() {
            details.operands.push(clean_context_text(&*lit, code));
        }
        if let Some(sub) = div.divideIntoGivingStatement() {
            details.is_giving = true;
            if let Some(id) = sub.identifier() {
                details.operands.push(clean_context_text(&*id, code));
            } else if let Some(lit) = sub.literal() {
                details.operands.push(clean_context_text(&*lit, code));
            }
            if let Some(gp) = sub.divideGivingPhrase() {
                for g in gp.divideGiving_all() {
                    if let Some(gid) = g.identifier() {
                        details.targets.push(clean_context_text(&*gid, code));
                    }
                }
            }
        } else if let Some(sub) = div.divideByGivingStatement() {
            details.is_giving = true;
            if let Some(id) = sub.identifier() {
                details.operands.push(clean_context_text(&*id, code));
            } else if let Some(lit) = sub.literal() {
                details.operands.push(clean_context_text(&*lit, code));
            }
            if let Some(gp) = sub.divideGivingPhrase() {
                for g in gp.divideGiving_all() {
                    if let Some(gid) = g.identifier() {
                        details.targets.push(clean_context_text(&*gid, code));
                    }
                }
            }
        } else if let Some(sub) = div.divideIntoStatement() {
            for into in sub.divideInto_all() {
                if let Some(id) = into.identifier() {
                    details.targets.push(clean_context_text(&*id, code));
                }
            }
        }
        if let Some(rem) = div.divideRemainder() {
            details.remainder = Some(clean_context_text(&*rem, code));
        }
        "DIVIDE"
    } else if let Some(read) = ctx.readStatement() {
        details.operation = Some("READ".to_owned());
        details.expression = Some(raw_text.clone());
        if let Some(f) = read.fileName() {
            details.file = Some(f.get_text());
        }
        "READ"
    } else if let Some(write) = ctx.writeStatement() {
        details.operation = Some("WRITE".to_owned());
        details.expression = Some(raw_text.clone());
        if let Some(rec) = write.recordName() {
            details.file = Some(rec.get_text());
        }
        "WRITE"
    } else if let Some(rew) = ctx.rewriteStatement() {
        details.operation = Some("REWRITE".to_owned());
        details.expression = Some(raw_text.clone());
        if let Some(rec) = rew.recordName() {
            details.file = Some(rec.get_text());
        }
        "REWRITE"
    } else if let Some(del) = ctx.deleteStatement() {
        details.operation = Some("DELETE".to_owned());
        details.expression = Some(raw_text.clone());
        if let Some(f) = del.fileName() {
            details.file = Some(f.get_text());
        }
        "DELETE"
    } else if ctx.openStatement().is_some() {
        details.operation = Some("OPEN".to_owned());
        details.expression = Some(raw_text.clone());
        "OPEN"
    } else if ctx.closeStatement().is_some() {
        details.operation = Some("CLOSE".to_owned());
        details.expression = Some(raw_text.clone());
        "CLOSE"
    } else if let Some(st) = ctx.startStatement() {
        details.operation = Some("START".to_owned());
        details.expression = Some(raw_text.clone());
        if let Some(f) = st.fileName() {
            details.file = Some(f.get_text());
        }
        "START"
    } else if let Some(set) = ctx.setStatement() {
        details.operation = Some("SET".to_owned());
        details.expression = Some(raw_text.clone());
        let set_tos = set.setToStatement_all();
        if !set_tos.is_empty() {
            for st in set_tos {
                for to in st.setTo_all() {
                    details.targets.push(clean_context_text(&*to, code));
                }
                for val in st.setToValue_all() {
                    details.operands.push(clean_context_text(&*val, code));
                }
            }
        } else if let Some(sb) = set.setUpDownByStatement() {
            for to in sb.setTo_all() {
                details.targets.push(clean_context_text(&*to, code));
            }
            if let Some(bv) = sb.setByValue() {
                details.operands.push(clean_context_text(&*bv, code));
            }
        }
        "SET"
    } else if let Some(str_stmt) = ctx.stringStatement() {
        details.operation = Some("STRING".to_owned());
        details.expression = Some(raw_text.clone());
        for sp in str_stmt.stringSendingPhrase_all() {
            for s in sp.stringSending_all() {
                details.operands.push(clean_context_text(&*s, code));
            }
            if let Some(delim) = sp.stringDelimitedByPhrase() {
                details.operands.push(clean_context_text(&*delim, code));
            }
        }
        if let Some(into_p) = str_stmt.stringIntoPhrase() {
            if let Some(id) = into_p.identifier() {
                let into_text = clean_context_text(&*id, code);
                details.into = Some(into_text.clone());
                details.targets.push(into_text);
            }
        }
        if let Some(ptr) = str_stmt.stringWithPointerPhrase() {
            if let Some(q) = ptr.qualifiedDataName() {
                details.targets.push(clean_context_text(&*q, code));
            }
        }
        "STRING"
    } else if let Some(unstr) = ctx.unstringStatement() {
        details.operation = Some("UNSTRING".to_owned());
        details.expression = Some(raw_text.clone());
        if let Some(sp) = unstr.unstringSendingPhrase() {
            if let Some(id) = sp.identifier() {
                details.operands.push(clean_context_text(&*id, code));
            }
            if let Some(delim) = sp.unstringDelimitedByPhrase() {
                details.operands.push(clean_context_text(&*delim, code));
            }
        }
        if let Some(into_p) = unstr.unstringIntoPhrase() {
            for target in into_p.unstringInto_all() {
                details.targets.push(clean_context_text(&*target, code));
            }
        }
        "UNSTRING"
    } else if ctx.inspectStatement().is_some() {
        details.operation = Some("INSPECT".to_owned());
        details.expression = Some(raw_text.clone());
        "INSPECT"
    } else if ctx.searchStatement().is_some() {
        details.operation = Some("SEARCH".to_owned());
        details.expression = Some(raw_text.clone());
        "SEARCH"
    } else if ctx.gobackStatement().is_some() {
        details.operation = Some("GOBACK".to_owned());
        "GOBACK"
    } else if ctx.stopStatement().is_some() {
        details.operation = Some("STOP".to_owned());
        details.expression = Some(raw_text.clone());
        "STOP"
    } else if ctx.exitStatement().is_some() {
        details.operation = Some("EXIT".to_owned());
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
        details.raw_payload = Some(clean_exec_payload(&lines, "*>EXECCICS"));
        "EXEC_CICS"
    } else if ctx.execSqlImsStatement().is_some() {
        details.subsystem = Some("SQLIMS".to_owned());
        details.raw_payload = Some(raw_text.clone());
        "EXEC_SQLIMS"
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

fn apply_perform_type(pt: &PerformTypeContext<'_>, code: &str, details: &mut StatementDetails) {
    if let Some(times) = pt.performTimes() {
        details.perform_type = Some("TIMES".to_owned());
        details.times_expr = Some(clean_context_text(&*times, code));
    } else if let Some(until) = pt.performUntil() {
        details.perform_type = Some("UNTIL".to_owned());
        details.until_condition = Some(clean_context_text(&*until, code));
    } else if let Some(varying) = pt.performVarying() {
        details.perform_type = Some("VARYING".to_owned());
        details.varying_expr = Some(clean_context_text(&*varying, code));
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
