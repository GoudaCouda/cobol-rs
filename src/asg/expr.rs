use super::clean_context_text;
use crate::grammar::cobolparser::{
    CobolParserContext, ConditionNameReferenceContext, ConditionNameReferenceContextAttrs,
    FunctionCallContext, InDataContextAttrs, InFileContextAttrs, InSectionContextAttrs,
    InTableContextAttrs, LiteralContext, LiteralContextAttrs, ProcedureNameContext,
    ProcedureNameContextAttrs, QualifiedDataNameContext, QualifiedDataNameContextAttrs,
    QualifiedDataNameFormat1ContextAttrs, QualifiedDataNameFormat2ContextAttrs,
    QualifiedDataNameFormat3ContextAttrs, QualifiedDataNameFormat4ContextAttrs,
    QualifiedInDataContextAttrs, ReferenceModifierContextAttrs, SpecialRegisterContext,
    SpecialRegisterContextAttrs, TableCallContext, TableCallContextAttrs,
    RULE_conditionNameReference, RULE_functionCall, RULE_integerLiteral, RULE_literal,
    RULE_procedureName, RULE_qualifiedDataName, RULE_specialRegister, RULE_statement,
    RULE_tableCall,
};
use antlr4rust::parser_rule_context::cast;

/// Typed ASG data-item reference extracted directly from a `qualifiedDataName` / `tableCall` AST node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataCallAsg {
    pub base_name: String,
    pub qualifiers: Vec<String>,
    pub raw_field_name: String,
    pub in_function: bool,
    pub in_subscript: bool,
    pub has_ref_mod: bool,
}

/// Typed ASG reference modification (`item(offset:length)`) extracted from `referenceModifier`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefModAsg {
    pub field_name: String,
    pub base_name: String,
    pub qualifiers: Vec<String>,
    pub offset_expr: String,
    pub length_expr: Option<String>,
}

/// Typed ASG literal extracted from a `literal` AST node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiteralAsg {
    pub raw: String,
    pub unquoted: String,
    pub is_quoted: bool,
    pub in_function: bool,
    pub in_subscript: bool,
}

/// Typed ASG procedure reference extracted from a `procedureName` AST node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProcedureCallAsg {
    pub name: String,
    pub section: Option<String>,
}

/// All typed ASG calls, reference modifications, literals, and procedure references
/// collected by walking a parse-tree subtree.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExprCallsAsg {
    pub data_calls: Vec<DataCallAsg>,
    pub ref_mods: Vec<RefModAsg>,
    pub literals: Vec<LiteralAsg>,
    pub procedure_calls: Vec<ProcedureCallAsg>,
    pub length_of_targets: Vec<String>,
}

/// Walk any COBOL parse-tree node and collect typed `DataCallAsg`, `RefModAsg`,
/// `LiteralAsg`, and `ProcedureCallAsg` entries without string re-parsing.
pub fn collect_expr_calls<'input, C>(node: &C, code: &str) -> ExprCallsAsg
where
    C: CobolParserContext<'input> + ?Sized,
{
    let mut out = ExprCallsAsg::default();
    visit_node(node, code, true, false, false, &mut out);
    out
}

fn walk_children<'input, C>(
    node: &C,
    code: &str,
    in_function: bool,
    in_subscript: bool,
    out: &mut ExprCallsAsg,
) where
    C: CobolParserContext<'input> + ?Sized,
{
    let count = node.get_child_count();
    for i in 0..count {
        let Some(child) = node.get_child(i) else {
            continue;
        };
        visit_node(&*child, code, false, in_function, in_subscript, out);
    }
}

fn visit_node<'input, C>(
    node: &C,
    code: &str,
    is_root: bool,
    in_function: bool,
    in_subscript: bool,
    out: &mut ExprCallsAsg,
) where
    C: CobolParserContext<'input> + ?Sized,
{
    let rule_idx = node.get_rule_index();
    if !is_root && rule_idx == RULE_statement {
        return;
    }
    if rule_idx == RULE_specialRegister {
        let sr = cast::<_, SpecialRegisterContext<'input>>(node);
        if sr.LENGTH().is_some() {
            if let Some(id) = sr.identifier() {
                let mut inner = ExprCallsAsg::default();
                visit_node(&*id, code, false, in_function, in_subscript, &mut inner);
                for dc in &inner.data_calls {
                    out.length_of_targets.push(dc.base_name.clone());
                }
                out.ref_mods.extend(inner.ref_mods);
                out.literals.extend(inner.literals);
                out.procedure_calls.extend(inner.procedure_calls);
                out.length_of_targets.extend(inner.length_of_targets);
            }
            return;
        }
    }
    if rule_idx == RULE_functionCall {
        let fn_ctx = cast::<_, FunctionCallContext<'input>>(node);
        walk_children(fn_ctx, code, true, in_subscript, out);
        return;
    }
    if rule_idx == RULE_tableCall {
        let tc = cast::<_, TableCallContext<'input>>(node);
        if let Some(qdn) = tc.qualifiedDataName() {
            let mut data_call =
                extract_qualified_data_name(&qdn, code, in_function, in_subscript);
            let upper_base = data_call.base_name.to_ascii_uppercase();
            if matches!(upper_base.as_str(), "DFHRESP" | "DFHVALUE")
                && data_call.qualifiers.is_empty()
            {
                let raw = clean_context_text(tc, code);
                let unquoted = raw.split_whitespace().collect::<String>().to_ascii_uppercase();
                out.literals.push(LiteralAsg {
                    raw,
                    unquoted,
                    is_quoted: false,
                    in_function,
                    in_subscript,
                });
                return;
            }
            if let Some(rm) = tc.referenceModifier() {
                data_call.has_ref_mod = true;
                let offset_expr = rm
                    .characterPosition()
                    .map(|cp| clean_context_text(&*cp, code))
                    .unwrap_or_default();
                let length_expr = rm.length().map(|l| clean_context_text(&*l, code));
                out.ref_mods.push(RefModAsg {
                    field_name: data_call.raw_field_name.clone(),
                    base_name: data_call.base_name.clone(),
                    qualifiers: data_call.qualifiers.clone(),
                    offset_expr,
                    length_expr,
                });
            }
            for sub in tc.subscript_all() {
                walk_children(&*sub, code, in_function, true, out);
            }
            out.data_calls.push(data_call);
            if let Some(rm) = tc.referenceModifier() {
                walk_children(&*rm, code, in_function, true, out);
            }
            return;
        }
        for sub in tc.subscript_all() {
            walk_children(&*sub, code, in_function, true, out);
        }
        if let Some(rm) = tc.referenceModifier() {
            walk_children(&*rm, code, in_function, true, out);
        }
        return;
    }
    if rule_idx == RULE_qualifiedDataName {
        let qdn = cast::<_, QualifiedDataNameContext<'input>>(node);
        out.data_calls.push(extract_qualified_data_name(
            qdn,
            code,
            in_function,
            in_subscript,
        ));
        return;
    }
    if rule_idx == RULE_conditionNameReference {
        let cnr = cast::<_, ConditionNameReferenceContext<'input>>(node);
        let base_name = cnr
            .conditionName()
            .map(|c| clean_context_text(&*c, code))
            .unwrap_or_else(|| clean_context_text(cnr, code));
        let mut qualifiers = Vec::new();
        for ind in cnr.inData_all() {
            if let Some(dn) = ind.dataName() {
                qualifiers.push(clean_context_text(&*dn, code));
            }
        }
        if let Some(inf) = cnr.inFile() {
            if let Some(fnm) = inf.fileName() {
                qualifiers.push(clean_context_text(&*fnm, code));
            }
        }
        for sub_ref in cnr.conditionNameSubscriptReference_all() {
            walk_children(&*sub_ref, code, in_function, true, out);
        }
        out.data_calls.push(DataCallAsg {
            base_name,
            qualifiers,
            raw_field_name: clean_context_text(cnr, code),
            in_function,
            in_subscript,
            has_ref_mod: false,
        });
        return;
    }
    if rule_idx == RULE_integerLiteral {
        let raw = clean_context_text(node, code);
        if !raw.is_empty() {
            out.literals.push(LiteralAsg {
                unquoted: raw.clone(),
                raw,
                is_quoted: false,
                in_function,
                in_subscript,
            });
        }
        return;
    }
    if rule_idx == RULE_literal {
        let lit = cast::<_, LiteralContext<'input>>(node);
        let raw = clean_context_text(lit, code);
        let is_quoted =
            (raw.starts_with('\'') && raw.ends_with('\'')) || (raw.starts_with('"') && raw.ends_with('"'));
        let unquoted = if lit.figurativeConstant().is_some() {
            raw.to_ascii_uppercase()
        } else {
            unquote_cobol_literal(&raw)
        };
        out.literals.push(LiteralAsg {
            raw,
            unquoted,
            is_quoted,
            in_function,
            in_subscript,
        });
        return;
    }
    if rule_idx == RULE_procedureName {
        let pn = cast::<_, ProcedureNameContext<'input>>(node);
        let name = pn
            .paragraphName()
            .map(|p| clean_context_text(&*p, code))
            .or_else(|| pn.sectionName().map(|s| clean_context_text(&*s, code)))
            .unwrap_or_else(|| clean_context_text(pn, code));
        let section = pn
            .inSection()
            .and_then(|ins| ins.sectionName())
            .map(|s| clean_context_text(&*s, code));
        out.procedure_calls.push(ProcedureCallAsg { name, section });
        return;
    }
    walk_children(node, code, in_function, in_subscript, out);
}

fn extract_qualified_data_name<'input>(
    qdn: &QualifiedDataNameContext<'input>,
    code: &str,
    in_function: bool,
    in_subscript: bool,
) -> DataCallAsg {
    let mut base_name = String::new();
    let mut qualifiers = Vec::new();
    let raw_field_name = clean_context_text(qdn, code)
        .split_whitespace()
        .collect::<String>();

    if let Some(f1) = qdn.qualifiedDataNameFormat1() {
        if let Some(dn) = f1.dataName() {
            base_name = clean_context_text(&*dn, code);
        } else if let Some(cn) = f1.conditionName() {
            base_name = clean_context_text(&*cn, code);
        }
        for q in f1.qualifiedInData_all() {
            if let Some(ind) = q.inData() {
                if let Some(dn) = ind.dataName() {
                    qualifiers.push(clean_context_text(&*dn, code));
                }
            } else if let Some(intbl) = q.inTable() {
                if let Some(tc) = intbl.tableCall() {
                    if let Some(inner_q) = tc.qualifiedDataName() {
                        qualifiers.push(clean_context_text(&*inner_q, code));
                    }
                }
            }
        }
        if let Some(inf) = f1.inFile() {
            if let Some(fnm) = inf.fileName() {
                qualifiers.push(clean_context_text(&*fnm, code));
            }
        }
    } else if let Some(f2) = qdn.qualifiedDataNameFormat2() {
        if let Some(pi) = f2.paragraphName() {
            base_name = clean_context_text(&*pi, code);
        }
        if let Some(ins) = f2.inSection() {
            if let Some(sec) = ins.sectionName() {
                qualifiers.push(clean_context_text(&*sec, code));
            }
        }
    } else if let Some(f3) = qdn.qualifiedDataNameFormat3() {
        if let Some(tf) = f3.textName() {
            base_name = clean_context_text(&*tf, code);
        }
        if let Some(inl) = f3.inLibrary() {
            qualifiers.push(clean_context_text(&*inl, code));
        }
    } else if let Some(f4) = qdn.qualifiedDataNameFormat4() {
        if f4.LINAGE_COUNTER().is_some() {
            base_name = "LINAGE-COUNTER".to_owned();
        }
        if let Some(inf) = f4.inFile() {
            if let Some(fnm) = inf.fileName() {
                qualifiers.push(clean_context_text(&*fnm, code));
            }
        }
    }

    if base_name.is_empty() {
        base_name = clean_context_text(qdn, code);
    }

    DataCallAsg {
        base_name,
        qualifiers,
        raw_field_name,
        in_function,
        in_subscript,
        has_ref_mod: false,
    }
}

fn unquote_cobol_literal(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.len() >= 2 {
        if trimmed.starts_with('\'') && trimmed.ends_with('\'') {
            return trimmed[1..trimmed.len() - 1].replace("''", "'");
        }
        if trimmed.starts_with('"') && trimmed.ends_with('"') {
            return trimmed[1..trimmed.len() - 1].replace("\"\"", "\"");
        }
    }
    trimmed.to_owned()
}

#[cfg(test)]
mod tests {
    use super::collect_expr_calls;
    use crate::cobol_runner::parse_cobol;
    use crate::grammar::cobolparser::{
        CompilationUnitContextAttrs, ParagraphContextAttrs, ParagraphsContextAttrs,
        ProcedureDivisionBodyContextAttrs, ProcedureDivisionContextAttrs, ProgramUnitContextAttrs,
        SentenceContextAttrs, StartRuleContextAttrs,
    };
    use crate::preprocessor::{preprocess_str, PreprocessParams};
    use crate::SourceFormat;

    #[test]
    fn collects_typed_calls_ref_mods_and_literals_without_leaking_nested_statements() {
        let cobol = r#"       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXPRTEST.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 DFHCOMMAREA.
          05 COMM-OPENED PIC X(10).
       01 MIN-RANGE PIC 9(3).
       PROCEDURE DIVISION.
       MAIN-PARA.
           IF FUNCTION ACOS(0.5) >= MIN-RANGE
               MOVE 'INNER' TO COMM-OPENED IN DFHCOMMAREA(1:2)
           END-IF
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
            preprocess_str(cobol, "EXPRTEST.cbl", &params, &mut active).expect("preprocess_str");
        let tree = parse_cobol(&code, false).expect("parse_cobol");
        let cu = tree.compilationUnit().unwrap();
        let pu = cu.programUnit(0).unwrap();
        let pd = pu.procedureDivision().unwrap();
        let body = pd.procedureDivisionBody().unwrap();
        let paras = body.paragraphs().unwrap();
        let para = &paras.paragraph_all()[0];
        let if_stmt = &para.sentence(0).unwrap().statement_all()[0];

        let calls = collect_expr_calls(&**if_stmt, &code);
        assert!(calls.literals.iter().any(|l| l.unquoted == "0.5" && l.in_function));
        assert!(!calls.literals.iter().any(|l| l.unquoted == "INNER"));
        assert!(calls.data_calls.iter().any(|d| d.base_name == "MIN-RANGE"));
        assert!(calls.ref_mods.is_empty());
    }
}
