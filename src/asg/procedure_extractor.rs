mod resolved;
pub use resolved::{resolved_blocks, Operation, ResolvedBlock, ResolvedStatement, SqlHost};

use super::{
    data_extractor::ExtractedDataDivision,
    expr::ExprCallsAsg,
    procedure::{ParagraphAsg, ProcedureDivisionAsg, SectionAsg},
    statement_asg::{LiteralTrimMode, StatementAsg, TypedRoleExpr},
    symbols::SymbolTable,
};
use serde_json::{json, Map, Value};
use std::collections::HashMap;

pub struct ExtractedProcedureDivision {
    pub using_parameters: Vec<Value>,
    pub giving_parameter: Option<String>,
    pub giving_field_id: Option<String>,
    pub sections: Vec<Value>,
    pub paragraphs: Vec<Value>,
    pub total_asg_paragraphs: usize,
    pub total_asg_statements: usize,
    pub total_asg_calls: usize,
    pub asg_paragraph_calls: Map<String, Value>,
}

#[derive(Clone, Debug)]
struct StatementIr {
    open_files: Vec<(super::statement_asg::OpenMode, String)>,
    stmt_type: String,
    operation: Option<String>,
    target: Option<String>,
    thru: Option<String>,
    perform_call_text: Option<String>,
    depending_on: Option<String>,
    from_expr: Option<String>,
    to_targets: Vec<String>,
    operands: Vec<String>,
    targets: Vec<String>,
    condition: Option<String>,
    perform_type: Option<String>,
    times_expr: Option<String>,
    until_condition: Option<String>,
    varying_expr: Option<String>,
    remainder: Option<String>,
    expression: Option<String>,
    into: Option<String>,
    key: Option<String>,
    file: Option<String>,
    record: Option<String>,
    program: Option<String>,
    giving: Option<String>,
    using_parameters: Vec<String>,
    call_arguments: Vec<Value>,
    alter_targets: Vec<String>,
    is_inline: bool,
    is_corresponding: bool,
    corresponding_text: Option<String>,
    subsystem: Option<String>,
    raw_payload: Option<String>,
    raw_text: String,
    source_field_ids: Vec<String>,
    target_field_ids: Vec<String>,
    asg_calls: usize,
    condition88_names: Vec<String>,
    literal_values: Vec<String>,
    ref_modifications: Vec<Value>,
    then_statements: Vec<StatementIr>,
    else_statements: Vec<StatementIr>,
    nested_statements: Vec<StatementIr>,
    when_branches: Vec<(Vec<String>, Vec<StatementIr>)>,
    search_when_branches: Vec<(Option<String>, Vec<StatementIr>)>,
    when_other_statements: Vec<StatementIr>,
    invalid_key_statements: Vec<StatementIr>,
    not_invalid_key_statements: Vec<StatementIr>,
    on_exception_statements: Vec<StatementIr>,
    not_on_exception_statements: Vec<StatementIr>,
    at_end_statements: Vec<StatementIr>,
    not_at_end_statements: Vec<StatementIr>,
    on_size_error_statements: Vec<StatementIr>,
    not_on_size_error_statements: Vec<StatementIr>,
    on_overflow_statements: Vec<StatementIr>,
    not_on_overflow_statements: Vec<StatementIr>,
    aux_nested_statements: Vec<StatementIr>,
    location: super::SourceLocation,
}

fn file_records(data: &ExtractedDataDivision) -> HashMap<String, Vec<String>> {
    let mut file_to_record_ids: HashMap<String, Vec<String>> = HashMap::new();
    for (fd_name, _, records) in &data.file_section {
        let ids: Vec<String> = records.iter().map(|r| r.id.clone()).collect();
        if !ids.is_empty() {
            file_to_record_ids.insert(fd_name.trim().to_ascii_uppercase(), ids);
        }
    }
    file_to_record_ids
}

pub fn extract_procedure_division(
    asg: &ProcedureDivisionAsg,
    data: &ExtractedDataDivision,
) -> ExtractedProcedureDivision {
    let mut using_parameters = Vec::new();
    let mut total_calls = 0usize;
    for up in &asg.using_parameters {
        let fid = data.symbol_table.resolve_expr(&up.name).map(|r| r.field_id);
        if fid.is_some() {
            total_calls += 1;
        }
        let mut obj = Map::new();
        obj.insert("ordinal".into(), json!(up.ordinal));
        obj.insert("name".into(), json!(up.name));
        if let Some(id) = fid {
            obj.insert("fieldId".into(), json!(id));
        }
        obj.insert("mode".into(), json!(up.mode));
        using_parameters.push(Value::Object(obj));
    }

    let giving_field_id = asg
        .giving_parameter
        .as_deref()
        .and_then(|g| data.symbol_table.resolve_expr(g).map(|r| r.field_id));

    let file_to_record_ids = file_records(data);

    let mut total_statements = 0usize;
    for s in &asg.top_level_statements {
        let mapped = map_statement(s, &data.symbol_table, &file_to_record_ids);
        let mut all_nested = Vec::new();
        collect_nested(&mapped, &mut all_nested);
        for n in all_nested {
            total_calls += n.asg_calls;
        }
    }
    let mut sections_json = Vec::new();
    for sec in &asg.sections {
        total_statements += sec.statements.len();
        let mapped_stmts: Vec<StatementIr> = sec
            .statements
            .iter()
            .map(|s| map_statement(s, &data.symbol_table, &file_to_record_ids))
            .collect();
        for mapped in &mapped_stmts {
            let mut all_nested = Vec::new();
            collect_nested(mapped, &mut all_nested);
            for n in all_nested {
                total_calls += n.asg_calls;
            }
        }
        sections_json.push(section_to_json(sec, &mapped_stmts));
    }

    struct ParaIrEntry {
        para: ParagraphAsg,
        stmts: Vec<StatementIr>,
        successors: Vec<String>,
        is_terminal: bool,
        fallthrough: Option<String>,
    }
    let mut para_ir_list: Vec<ParaIrEntry> = Vec::new();
    let mut para_index_by_name: HashMap<String, usize> = HashMap::new();

    for (idx, p) in asg.paragraphs.iter().enumerate() {
        total_statements += p.statements.len();
        let stmts: Vec<StatementIr> = p
            .statements
            .iter()
            .map(|s| map_statement(s, &data.symbol_table, &file_to_record_ids))
            .collect();

        let mut all_nested = Vec::new();
        for s in &stmts {
            collect_nested(s, &mut all_nested);
        }

        let mut successors = Vec::new();
        for s in &all_nested {
            if s.stmt_type == "PERFORM" {
                if let Some(t) = &s.target {
                    if !successors.contains(t) {
                        successors.push(t.clone());
                    }
                }
            } else if s.stmt_type == "GO_TO" {
                if let Some(t) = &s.target {
                    if !successors.contains(t) {
                        successors.push(t.clone());
                    }
                }
                if let Some(dep) = &s.depending_on {
                    for tok in extract_depending_targets(dep) {
                        if !successors.contains(&tok) {
                            successors.push(tok);
                        }
                    }
                }
            }
        }

        let is_terminal = stmts
            .last()
            .is_some_and(|last| last.stmt_type == "GOBACK" || last.stmt_type == "STOP");

        para_index_by_name.insert(p.name.to_ascii_uppercase(), idx);
        para_ir_list.push(ParaIrEntry {
            para: p.clone(),
            stmts,
            successors,
            is_terminal,
            fallthrough: None,
        });
    }

    let mut called_by: Vec<Vec<String>> = vec![Vec::new(); para_ir_list.len()];
    let mut asg_para_calls_map: HashMap<String, Vec<String>> = HashMap::new();
    for i in 0..para_ir_list.len() {
        if i + 1 < para_ir_list.len() {
            let is_term_or_goto = para_ir_list[i].is_terminal
                || para_ir_list[i].stmts.last().is_some_and(|last| {
                    last.stmt_type == "GO_TO"
                        && last.target.is_some()
                        && last.depending_on.is_none()
                });
            if !is_term_or_goto {
                para_ir_list[i].fallthrough = Some(para_ir_list[i + 1].para.name.clone());
            }
        }

        let caller_name = para_ir_list[i].para.name.clone();
        let mut all_nested = Vec::new();
        for s in &para_ir_list[i].stmts {
            collect_nested(s, &mut all_nested);
        }
        for s in all_nested {
            total_calls += s.asg_calls;
            if s.stmt_type == "ENTRY" {
                continue;
            }
            if s.stmt_type == "PERFORM" {
                if let Some(target) = &s.target {
                    if let Some(thru) = &s.thru {
                        let call_text = s
                            .perform_call_text
                            .clone()
                            .unwrap_or_else(|| format!("{target}THRU{thru}"));
                        if let Some(&j) = para_index_by_name.get(&target.to_ascii_uppercase()) {
                            let tname = para_ir_list[j].para.name.clone();
                            asg_para_calls_map.entry(tname.clone()).or_default().push(tname);
                        }
                        if let Some(&j) = para_index_by_name.get(&thru.to_ascii_uppercase()) {
                            let tname = para_ir_list[j].para.name.clone();
                            asg_para_calls_map.entry(tname.clone()).or_default().push(tname);
                        }
                        let mut in_range = false;
                        for (j, entry) in para_ir_list.iter().enumerate() {
                            if entry.para.name.eq_ignore_ascii_case(target) {
                                in_range = true;
                            }
                            if in_range {
                                if !called_by[j].contains(&caller_name) {
                                    called_by[j].push(caller_name.clone());
                                }
                                if !entry.para.name.eq_ignore_ascii_case(target)
                                    && !entry.para.name.eq_ignore_ascii_case(thru)
                                {
                                    asg_para_calls_map
                                        .entry(entry.para.name.clone())
                                        .or_default()
                                        .push(call_text.clone());
                                }
                                if entry.para.name.eq_ignore_ascii_case(thru) {
                                    break;
                                }
                            }
                        }
                    } else if let Some(&j) = para_index_by_name.get(&target.to_ascii_uppercase()) {
                        if !called_by[j].contains(&caller_name) {
                            called_by[j].push(caller_name.clone());
                        }
                        let tname = para_ir_list[j].para.name.clone();
                        asg_para_calls_map.entry(tname.clone()).or_default().push(tname);
                    }
                }
            } else if s.stmt_type == "GO_TO" {
                let mut targets = Vec::new();
                if let Some(t) = &s.target {
                    targets.push(t.clone());
                }
                if let Some(dep) = &s.depending_on {
                    for tok in extract_depending_targets(dep) {
                        if para_index_by_name.contains_key(&tok.to_ascii_uppercase()) {
                            targets.push(tok);
                        }
                    }
                }
                for target in targets {
                    if let Some(&j) = para_index_by_name.get(&target.to_ascii_uppercase()) {
                        if !called_by[j].contains(&caller_name) {
                            called_by[j].push(caller_name.clone());
                        }
                        let tname = para_ir_list[j].para.name.clone();
                        asg_para_calls_map.entry(tname.clone()).or_default().push(tname);
                    }
                }
            } else if s.stmt_type == "ALTER" {
                for target in &s.alter_targets {
                    if let Some(&j) = para_index_by_name.get(&target.to_ascii_uppercase()) {
                        let tname = para_ir_list[j].para.name.clone();
                        asg_para_calls_map.entry(tname.clone()).or_default().push(tname);
                    }
                }
            }
        }
    }

    let mut asg_paragraph_calls = Map::new();
    for entry in &para_ir_list {
        if let Some(calls) = asg_para_calls_map.remove(&entry.para.name) {
            asg_paragraph_calls.insert(entry.para.name.clone(), json!(calls));
        }
    }

    let mut paragraphs_json = Vec::with_capacity(para_ir_list.len());
    for (idx, entry) in para_ir_list.into_iter().enumerate() {
        let mut map = Map::new();
        map.insert("name".into(), json!(entry.para.name));
        if let Some(sec) = entry.para.section_parent {
            map.insert("sectionParent".into(), json!(sec));
        }
        map.insert("location".into(), entry.para.location.to_json());
        if !called_by[idx].is_empty() {
            map.insert("calledBy".into(), json!(called_by[idx]));
        }
        if !entry.successors.is_empty() {
            map.insert("successors".into(), json!(entry.successors));
        }
        if entry.is_terminal {
            map.insert("isTerminal".into(), json!(true));
        }
        if let Some(ft) = entry.fallthrough {
            map.insert("fallthroughSuccessor".into(), json!(ft));
        }
        if !entry.stmts.is_empty() {
            map.insert(
                "statements".into(),
                Value::Array(entry.stmts.iter().map(StatementIr::to_json).collect()),
            );
        }
        paragraphs_json.push(Value::Object(map));
    }

    ExtractedProcedureDivision {
        using_parameters,
        giving_parameter: asg.giving_parameter.clone(),
        giving_field_id,
        sections: sections_json,
        paragraphs: paragraphs_json,
        total_asg_paragraphs: asg.paragraphs.len(),
        total_asg_statements: total_statements,
        total_asg_calls: total_calls,
        asg_paragraph_calls,
    }
}

fn section_to_json(sec: &SectionAsg, mapped_stmts: &[StatementIr]) -> Value {
    let mut map = Map::new();
    map.insert("name".into(), json!(sec.name));
    map.insert("location".into(), sec.location.to_json());
    push_stmt_list(&mut map, "statements", mapped_stmts);
    if !sec.paragraph_names.is_empty() {
        map.insert("paragraphNames".into(), json!(sec.paragraph_names));
    }
    Value::Object(map)
}

fn collect_nested<'a>(stmt: &'a StatementIr, acc: &mut Vec<&'a StatementIr>) {
    acc.push(stmt);
    for list in [
        &stmt.then_statements,
        &stmt.else_statements,
        &stmt.nested_statements,
    ] {
        for s in list {
            collect_nested(s, acc);
        }
    }
    for (_, stmts) in &stmt.when_branches {
        for s in stmts {
            collect_nested(s, acc);
        }
    }
    for (_, stmts) in &stmt.search_when_branches {
        for s in stmts {
            collect_nested(s, acc);
        }
    }
    for list in [
        &stmt.when_other_statements,
        &stmt.invalid_key_statements,
        &stmt.not_invalid_key_statements,
        &stmt.on_exception_statements,
        &stmt.not_on_exception_statements,
        &stmt.at_end_statements,
        &stmt.not_at_end_statements,
        &stmt.on_size_error_statements,
        &stmt.not_on_size_error_statements,
        &stmt.on_overflow_statements,
        &stmt.not_on_overflow_statements,
        &stmt.aux_nested_statements,
    ] {
        for s in list {
            collect_nested(s, acc);
        }
    }
}

fn extract_depending_targets(dep: &str) -> Vec<String> {
    let upper = dep.to_ascii_uppercase();
    let before = if let Some(idx) = upper.find("DEPENDING") {
        &dep[..idx]
    } else {
        dep
    };
    before
        .split(|c: char| c.is_ascii_whitespace() || c == ',')
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}

fn map_statement(
    stmt: &StatementAsg,
    symbols: &SymbolTable,
    file_to_record_ids: &HashMap<String, Vec<String>>,
) -> StatementIr {
    let mut source_field_ids = Vec::new();
    let mut target_field_ids = Vec::new();
    let mut asg_calls = if stmt.stmt_type == "ENTRY" {
        stmt.details.using_parameters.len()
    } else {
        0
    };
    let mut condition88_names = Vec::new();
    let mut literal_values = Vec::new();
    let mut ref_modifications = Vec::new();
    for rm in &stmt.details.expr_calls.ref_mods {
        let mut chain = Vec::with_capacity(1 + rm.qualifiers.len());
        chain.push(rm.base_name.as_str());
        for q in &rm.qualifiers {
            chain.push(q.as_str());
        }
        let mut obj = Map::new();
        if let Some(res) = symbols.resolve(&chain) {
            obj.insert("fieldId".into(), json!(res.field_id));
        }
        obj.insert("fieldName".into(), json!(rm.field_name));
        obj.insert("offsetExpr".into(), json!(rm.offset_expr));
        if let Some(len) = &rm.length_expr {
            obj.insert("lengthExpr".into(), json!(len));
        }
        ref_modifications.push(Value::Object(obj));
    }

    for name in &stmt.details.expr_calls.length_of_targets {
        if symbols.contains_name(name) {
            asg_calls += 1;
        }
    }

    for role in &stmt.details.source_exprs {
        asg_calls += resolve_typed_role_expr(
            role,
            false,
            symbols,
            &mut source_field_ids,
            &mut target_field_ids,
            &mut condition88_names,
            &mut literal_values,
        );
    }
    for role in &stmt.details.target_exprs {
        asg_calls += resolve_typed_role_expr(
            role,
            true,
            symbols,
            &mut source_field_ids,
            &mut target_field_ids,
            &mut condition88_names,
            &mut literal_values,
        );
    }

    if stmt.stmt_type == "READ" {
        let fd_rec_ids = stmt
            .details
            .file
            .as_deref()
            .and_then(|f| file_to_record_ids.get(&f.trim().to_ascii_uppercase()))
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        if stmt.details.into.is_some() {
            for rec_id in fd_rec_ids {
                if !source_field_ids.contains(rec_id) {
                    source_field_ids.push(rec_id.clone());
                }
            }
        } else {
            for rec_id in fd_rec_ids {
                if !target_field_ids.contains(rec_id) {
                    target_field_ids.push(rec_id.clone());
                }
            }
        }
    }

    let mut call_arguments = Vec::new();
    for (ordinal, arg) in stmt.details.call_args.iter().enumerate() {
        let mut arg_ids = Vec::new();
        asg_calls += resolve_call_arg_expr(
            &arg.calls,
            symbols,
            &mut arg_ids,
            &mut condition88_names,
            &mut literal_values,
        );
        for id in &arg_ids {
            if !source_field_ids.contains(id) {
                source_field_ids.push(id.clone());
            }
            if arg.mode == "BY_REFERENCE" && !target_field_ids.contains(id) {
                target_field_ids.push(id.clone());
            }
        }
        let mut obj = Map::new();
        obj.insert("ordinal".into(), json!(ordinal));
        obj.insert("name".into(), json!(arg.name));
        if let Some(primary) = arg_ids.first() {
            obj.insert("fieldId".into(), json!(primary));
        }
        obj.insert("mode".into(), json!(arg.mode));
        call_arguments.push(Value::Object(obj));
    }

    let map_list = |list: &[StatementAsg]| -> Vec<StatementIr> {
        list.iter()
            .map(|s| map_statement(s, symbols, file_to_record_ids))
            .collect()
    };

    StatementIr {
        open_files: stmt.details.open_files.clone(),
        stmt_type: stmt.stmt_type.clone(),
        operation: stmt.details.operation.clone(),
        target: stmt.details.target.clone(),
        thru: stmt.details.thru.clone(),
        perform_call_text: stmt.details.perform_call_text.clone(),
        depending_on: stmt.details.depending_on.clone(),
        from_expr: stmt.details.from_expr.clone(),
        to_targets: stmt.details.to_targets.clone(),
        operands: stmt.details.operands.clone(),
        targets: if stmt.stmt_type == "ENTRY" {
            Vec::new()
        } else {
            stmt.details.targets.clone()
        },
        condition: stmt.details.condition.clone(),
        perform_type: stmt.details.perform_type.clone(),
        times_expr: stmt.details.times_expr.clone(),
        until_condition: stmt.details.until_condition.clone(),
        varying_expr: stmt.details.varying_expr.clone(),
        remainder: stmt.details.remainder.clone(),
        expression: stmt.details.expression.clone(),
        into: stmt.details.into.clone(),
        key: stmt.details.key.clone(),
        file: stmt.details.file.clone(),
        record: stmt.details.record.clone(),
        program: stmt.details.program.clone(),
        giving: stmt.details.giving.clone(),
        using_parameters: stmt.details.using_parameters.clone(),
        call_arguments,
        alter_targets: if stmt.stmt_type == "ALTER" {
            stmt.details
                .expr_calls
                .procedure_calls
                .iter()
                .map(|p| p.name.clone())
                .collect()
        } else {
            Vec::new()
        },
        is_inline: stmt.details.is_inline,
        is_corresponding: stmt.details.is_corresponding,
        corresponding_text: stmt.details.corresponding_text.clone(),
        subsystem: stmt.details.subsystem.clone(),
        raw_payload: stmt.details.raw_payload.clone(),
        raw_text: stmt.raw_text.clone(),
        source_field_ids,
        target_field_ids,
        asg_calls,
        condition88_names,
        literal_values,
        ref_modifications,
        then_statements: map_list(&stmt.details.then_statements),
        else_statements: map_list(&stmt.details.else_statements),
        nested_statements: map_list(&stmt.details.nested_statements),
        when_branches: stmt
            .details
            .when_branches
            .iter()
            .map(|b| (b.conditions.clone(), map_list(&b.statements)))
            .collect(),
        search_when_branches: stmt
            .details
            .search_when_branches
            .iter()
            .map(|b| (b.condition.clone(), map_list(&b.statements)))
            .collect(),
        when_other_statements: map_list(&stmt.details.when_other_statements),
        invalid_key_statements: map_list(&stmt.details.invalid_key_statements),
        not_invalid_key_statements: map_list(&stmt.details.not_invalid_key_statements),
        on_exception_statements: map_list(&stmt.details.on_exception_statements),
        not_on_exception_statements: map_list(&stmt.details.not_on_exception_statements),
        at_end_statements: map_list(&stmt.details.at_end_statements),
        not_at_end_statements: map_list(&stmt.details.not_at_end_statements),
        on_size_error_statements: map_list(&stmt.details.on_size_error_statements),
        not_on_size_error_statements: map_list(&stmt.details.not_on_size_error_statements),
        on_overflow_statements: map_list(&stmt.details.on_overflow_statements),
        not_on_overflow_statements: map_list(&stmt.details.not_on_overflow_statements),
        aux_nested_statements: map_list(&stmt.details.aux_nested_statements),
        location: stmt.location.clone(),
    }
}

fn push_unique(vec: &mut Vec<String>, val: String) {
    if !vec.contains(&val) {
        vec.push(val);
    }
}

fn resolve_typed_role_expr(
    role: &TypedRoleExpr,
    is_target: bool,
    symbols: &SymbolTable,
    source_field_ids: &mut Vec<String>,
    target_field_ids: &mut Vec<String>,
    cond88_names: &mut Vec<String>,
    literal_values: &mut Vec<String>,
) -> usize {
    let mut asg_calls = 0usize;
    for dc in &role.calls.data_calls {
        if dc.in_function && !role.include_function_calls {
            continue;
        }
        let mut chain = Vec::with_capacity(1 + dc.qualifiers.len());
        chain.push(dc.base_name.as_str());
        for q in &dc.qualifiers {
            chain.push(q.as_str());
        }
        if let Some(resolved) = symbols.resolve(&chain) {
            let into_target = is_target && !dc.in_subscript;
            let dest = if into_target {
                &mut *target_field_ids
            } else {
                &mut *source_field_ids
            };
            if let Some(cname) = &resolved.cond88_name {
                if role.include_cond88 {
                    push_unique(cond88_names, cname.clone());
                    push_unique(dest, resolved.field_id.clone());
                    for v in &resolved.cond88_values {
                        push_unique(literal_values, v.clone());
                    }
                    for q in &dc.qualifiers {
                        if let Some(qres) = symbols.resolve(&[q.as_str()]) {
                            push_unique(dest, qres.field_id);
                            if qres.is_asg_resolved {
                                asg_calls += 1;
                            }
                        }
                    }
                } else {
                    push_unique(dest, resolved.field_id.clone());
                }
            } else {
                push_unique(dest, resolved.field_id.clone());
                if into_target && role.is_also_source {
                    push_unique(source_field_ids, resolved.field_id);
                }
                if resolved.is_asg_resolved && (!dc.has_ref_mod || dc.qualifiers.is_empty()) {
                    asg_calls += 1;
                }
            }
        }
    }
    if role.extract_literals {
        for pass_subscript in [false, true] {
            if pass_subscript && !role.include_subscript_literals {
                continue;
            }
            for lit in &role.calls.literals {
                if lit.in_subscript != pass_subscript {
                    continue;
                }
                if lit.in_function && !role.include_function_literals {
                    continue;
                }
                match role.literal_trim {
                    LiteralTrimMode::Trim => {
                        let trimmed = lit.unquoted.trim();
                        if !trimmed.is_empty() || lit.is_quoted {
                            push_unique(literal_values, trimmed.to_owned());
                        }
                    }
                    LiteralTrimMode::KeepRaw => {
                        if !lit.unquoted.is_empty() || lit.is_quoted {
                            push_unique(literal_values, lit.unquoted.clone());
                        }
                    }
                    LiteralTrimMode::KeepBoth => {
                        let trimmed = lit.unquoted.trim();
                        if !trimmed.is_empty() || lit.is_quoted {
                            push_unique(literal_values, trimmed.to_owned());
                        }
                        if trimmed != lit.unquoted.as_str()
                            && (!lit.unquoted.is_empty() || lit.is_quoted)
                        {
                            push_unique(literal_values, lit.unquoted.clone());
                        }
                    }
                }
            }
        }
    }
    asg_calls
}

fn resolve_call_arg_expr(
    calls: &ExprCallsAsg,
    symbols: &SymbolTable,
    arg_ids: &mut Vec<String>,
    cond88_names: &mut Vec<String>,
    literal_values: &mut Vec<String>,
) -> usize {
    let mut asg_calls = 0usize;
    for dc in &calls.data_calls {
        let mut chain = Vec::with_capacity(1 + dc.qualifiers.len());
        chain.push(dc.base_name.as_str());
        for q in &dc.qualifiers {
            chain.push(q.as_str());
        }
        if let Some(resolved) = symbols.resolve(&chain) {
            if let Some(cname) = &resolved.cond88_name {
                push_unique(cond88_names, cname.clone());
                push_unique(arg_ids, resolved.field_id);
                for v in &resolved.cond88_values {
                    push_unique(literal_values, v.clone());
                }
            } else {
                push_unique(arg_ids, resolved.field_id);
                if resolved.is_asg_resolved && (!dc.has_ref_mod || dc.qualifiers.is_empty()) {
                    asg_calls += 1;
                }
            }
        }
    }
    for lit in &calls.literals {
        let val = lit.unquoted.trim();
        if !val.is_empty() || lit.is_quoted {
            push_unique(literal_values, val.to_owned());
        }
    }
    asg_calls
}

impl StatementIr {
    fn to_json(&self) -> Value {
        let mut map = Map::new();
        map.insert("type".into(), json!(self.stmt_type));
        map.insert("location".into(), self.location.to_json());
        if !self.raw_text.is_empty() {
            map.insert("rawText".into(), json!(self.raw_text));
        }
        if let Some(v) = &self.operation {
            map.insert("operation".into(), json!(v));
        }
        if let Some(v) = &self.target {
            map.insert("target".into(), json!(v));
        }
        if let Some(v) = &self.thru {
            map.insert("thru".into(), json!(v));
        }
        if let Some(v) = &self.depending_on {
            map.insert("dependingOn".into(), json!(v));
        }
        if let Some(v) = &self.from_expr {
            map.insert("fromExpr".into(), json!(v));
        }
        if !self.to_targets.is_empty() {
            map.insert("toTargets".into(), json!(self.to_targets));
        }
        if !self.operands.is_empty()
            && !matches!(
                self.stmt_type.as_str(),
                "SET" | "STRING" | "UNSTRING" | "ADD" | "SUBTRACT" | "MULTIPLY" | "DIVIDE" | "INSPECT"
            )
        {
            if self.stmt_type == "EVALUATE" {
                map.insert("subjects".into(), json!(self.operands));
            } else {
                map.insert("operands".into(), json!(self.operands));
            }
        }
        if !self.ref_modifications.is_empty() {
            map.insert("refModifications".into(), Value::Array(self.ref_modifications.clone()));
        }
        if !self.targets.is_empty() && !matches!(self.stmt_type.as_str(), "INSPECT" | "ACCEPT") {
            map.insert("targets".into(), json!(self.targets));
        }
        if let Some(v) = &self.condition {
            map.insert("condition".into(), json!(v));
        }
        if let Some(v) = &self.perform_type {
            map.insert("performType".into(), json!(v));
        }
        if let Some(v) = &self.times_expr {
            map.insert("timesExpr".into(), json!(v));
        }
        if let Some(v) = &self.until_condition {
            map.insert("untilCondition".into(), json!(v));
        }
        if let Some(v) = &self.varying_expr {
            map.insert("varyingExpr".into(), json!(v));
        }
        if let Some(v) = &self.remainder {
            map.insert("remainder".into(), json!(v));
        }
        if let Some(v) = &self.expression {
            map.insert("expression".into(), json!(v));
        }
        if let Some(v) = &self.into {
            map.insert("into".into(), json!(v));
        }
        if let Some(v) = &self.key {
            map.insert("key".into(), json!(v));
        }
        if let Some(v) = &self.file {
            map.insert("file".into(), json!(v));
        }
        if let Some(v) = &self.record {
            map.insert("record".into(), json!(v));
        }
        if let Some(v) = &self.program {
            map.insert("program".into(), json!(v));
        }
        if let Some(v) = &self.giving {
            map.insert("giving".into(), json!(v));
        }
        if !self.using_parameters.is_empty() && self.stmt_type != "ENTRY" {
            map.insert("usingParameters".into(), json!(self.using_parameters));
        }
        if !self.call_arguments.is_empty() {
            map.insert("callArguments".into(), json!(self.call_arguments));
        }
        if self.is_inline {
            map.insert("isInline".into(), json!(true));
        }
        if self.is_corresponding {
            map.insert("isCorresponding".into(), json!(true));
        }
        if let Some(v) = &self.corresponding_text {
            map.insert("correspondingText".into(), json!(v));
        }
        if let Some(v) = &self.subsystem {
            map.insert("subsystem".into(), json!(v));
        }
        if let Some(v) = &self.raw_payload {
            map.insert("rawPayload".into(), json!(v));
        }
        if !self.source_field_ids.is_empty() {
            map.insert("sourceFieldIds".into(), json!(self.source_field_ids));
        }
        if !self.target_field_ids.is_empty() {
            map.insert("targetFieldIds".into(), json!(self.target_field_ids));
        }
        if !self.condition88_names.is_empty() {
            map.insert("condition88Names".into(), json!(self.condition88_names));
        }
        if !self.literal_values.is_empty() {
            map.insert("literalValues".into(), json!(self.literal_values));
        }
        push_stmt_list(&mut map, "thenStatements", &self.then_statements);
        push_stmt_list(&mut map, "elseStatements", &self.else_statements);
        push_stmt_list(&mut map, "nestedStatements", &self.nested_statements);
        if !self.when_branches.is_empty() {
            let branches: Vec<Value> = self
                .when_branches
                .iter()
                .map(|(conds, stmts)| {
                    let mut m = Map::new();
                    if !conds.is_empty() {
                        m.insert("conditions".into(), json!(conds));
                    }
                    push_stmt_list(&mut m, "statements", stmts);
                    Value::Object(m)
                })
                .collect();
            map.insert("whenBranches".into(), Value::Array(branches));
        }
        push_stmt_list(&mut map, "whenOtherStatements", &self.when_other_statements);
        if !self.search_when_branches.is_empty() {
            let branches: Vec<Value> = self
                .search_when_branches
                .iter()
                .map(|(cond, stmts)| {
                    let mut m = Map::new();
                    if let Some(c) = cond {
                        m.insert("condition".into(), json!(c));
                    }
                    let stmt_vals: Vec<Value> = stmts.iter().map(StatementIr::to_json).collect();
                    m.insert("statements".into(), json!(stmt_vals));
                    Value::Object(m)
                })
                .collect();
            map.insert("searchWhenBranches".into(), json!(branches));
        }
        push_stmt_list(&mut map, "invalidKeyStatements", &self.invalid_key_statements);
        push_stmt_list(&mut map, "notInvalidKeyStatements", &self.not_invalid_key_statements);
        push_stmt_list(&mut map, "onExceptionStatements", &self.on_exception_statements);
        push_stmt_list(&mut map, "notOnExceptionStatements", &self.not_on_exception_statements);
        push_stmt_list(&mut map, "atEndStatements", &self.at_end_statements);
        push_stmt_list(&mut map, "notAtEndStatements", &self.not_at_end_statements);
        push_stmt_list(&mut map, "onSizeErrorStatements", &self.on_size_error_statements);
        push_stmt_list(&mut map, "notOnSizeErrorStatements", &self.not_on_size_error_statements);
        push_stmt_list(&mut map, "onOverflowStatements", &self.on_overflow_statements);
        push_stmt_list(&mut map, "notOnOverflowStatements", &self.not_on_overflow_statements);
        Value::Object(map)
    }
}

fn push_stmt_list(map: &mut Map<String, Value>, key: &str, stmts: &[StatementIr]) {
    if !stmts.is_empty() {
        map.insert(
            key.into(),
            Value::Array(stmts.iter().map(StatementIr::to_json).collect()),
        );
    }
}

#[cfg(test)]
mod tests {
    fn extract_test_stmts(src: &str) -> Vec<serde_json::Value> {
        let params = crate::preprocessor::PreprocessParams {
            format: crate::SourceFormat::Fixed,
            directories: &[],
            extensions: &[],
            ignore_syntax_errors: false,
            resolver: None,
        };
        let mut active = Vec::new();
        let (code, source_map) =
            crate::preprocessor::preprocess_str(src, "TEST.cbl", &params, &mut active)
                .expect("preprocess_str");
        let tree = crate::cobol_runner::parse_cobol(&code, false).expect("parse_cobol");
        let data_asg =
            crate::asg::data::DataDivisionAsg::build_from_start(&tree, &code, &source_map);
        let proc_asg = crate::asg::procedure::ProcedureDivisionAsg::build_from_start(
            &tree,
            &code,
            &source_map,
        );
        let extracted_data =
            crate::asg::data_extractor::extract_data_division(&data_asg, "TEST.cbl");
        let extracted_proc = super::extract_procedure_division(&proc_asg, &extracted_data);
        extracted_proc.paragraphs[0]["statements"]
            .as_array()
            .expect("statements array")
            .clone()
    }

    #[test]
    fn lowers_subtract_multiply_divide_read_and_search_statements() {
        let cobol = r#"       IDENTIFICATION DIVISION.
       PROGRAM-ID. TESTPROG.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 WS-A PIC 9(4) VALUE 10.
       01 WS-B PIC 9(4) VALUE 2.
       01 WS-C PIC 9(4) VALUE 0.
       01 WS-REM PIC 9(4) VALUE 0.
       01 WS-EOF PIC X VALUE 'N'.
       01 WS-TBL.
          05 WS-ROW OCCURS 5 TIMES INDEXED BY WS-IDX.
             10 WS-KEY PIC X(4).
       PROCEDURE DIVISION.
       MAIN-PARA.
           SUBTRACT WS-B FROM WS-A
           SUBTRACT 1 FROM WS-A GIVING WS-C
           MULTIPLY WS-B BY WS-A
           MULTIPLY WS-B BY WS-A GIVING WS-C
           DIVIDE WS-B INTO WS-A GIVING WS-C REMAINDER WS-REM
           READ IN-FILE
               AT END MOVE 'Y' TO WS-EOF
               NOT AT END MOVE 'N' TO WS-EOF
           END-READ
           SEARCH WS-ROW
               AT END MOVE 'Y' TO WS-EOF
               WHEN WS-KEY(WS-IDX) = 'ABCD'
                   MOVE 'N' TO WS-EOF
           END-SEARCH
           INSPECT WS-KEY(1) TALLYING WS-A FOR ALL 'A'
           INSPECT WS-KEY(1) REPLACING ALL 'A' BY 'B'
           GOBACK.
"#;
        let stmts = extract_test_stmts(cobol);
        assert_eq!(stmts[0]["type"], "SUBTRACT");
        assert!(stmts[0].get("operands").is_none());
        assert_eq!(stmts[0]["targets"], serde_json::json!(["WS-A"]));
        assert!(stmts[0]["sourceFieldIds"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!("WS_L5_WS-A")));
        assert!(stmts[0]["targetFieldIds"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!("WS_L5_WS-A")));

        assert_eq!(stmts[1]["type"], "SUBTRACT");
        assert_eq!(stmts[1]["targets"], serde_json::json!(["WS-C"]));
        assert!(!stmts[1]["sourceFieldIds"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!("WS_L7_WS-C")));

        assert_eq!(stmts[2]["type"], "MULTIPLY");
        assert!(stmts[2].get("operands").is_none());
        assert_eq!(stmts[2]["targets"], serde_json::json!(["WS-A"]));
        assert!(stmts[2]["sourceFieldIds"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!("WS_L5_WS-A")));

        assert_eq!(stmts[3]["type"], "MULTIPLY");
        assert_eq!(stmts[3]["targets"], serde_json::json!(["WS-C"]));

        assert_eq!(stmts[4]["type"], "DIVIDE");
        assert_eq!(stmts[4]["targets"], serde_json::json!(["WS-C"]));
        assert!(stmts[4]["targetFieldIds"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!("WS_L8_WS-REM")));

        assert_eq!(stmts[5]["type"], "READ");
        assert_eq!(stmts[5]["atEndStatements"][0]["type"], "MOVE");
        assert_eq!(stmts[5]["notAtEndStatements"][0]["type"], "MOVE");

        assert_eq!(stmts[6]["type"], "SEARCH");
        assert_eq!(stmts[6]["atEndStatements"][0]["type"], "MOVE");
        assert_eq!(
            stmts[6]["searchWhenBranches"][0]["condition"],
            "WS-KEY(WS-IDX) = 'ABCD'"
        );
        assert_eq!(
            stmts[6]["searchWhenBranches"][0]["statements"][0]["type"],
            "MOVE"
        );

        assert_eq!(stmts[7]["type"], "INSPECT");
        assert!(stmts[7].get("targets").is_none());
        assert!(stmts[7]["targetFieldIds"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!("WS_L5_WS-A")));
        assert!(stmts[7]["sourceFieldIds"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!("WS_L12_WS-KEY")));

        assert_eq!(stmts[8]["type"], "INSPECT");
        assert!(stmts[8]["targetFieldIds"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!("WS_L12_WS-KEY")));
    }

    #[test]
    fn lowers_size_error_overflow_call_unstring_and_sqlims() {
        let cobol = r#"       IDENTIFICATION DIVISION.
       PROGRAM-ID. CLAUSES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 WS-A PIC 9(4) VALUE 10.
       01 WS-B PIC 9(4) VALUE 2.
       01 WS-RET PIC 9(4) VALUE 0.
       01 WS-SRC PIC X(20) VALUE 'A,B'.
       01 WS-OUT1 PIC X(10).
       01 WS-OUT2 PIC X(10).
       01 WS-DELIM PIC X(1).
       01 WS-CNT PIC 9(4).
       01 WS-PTR PIC 9(4) VALUE 1.
       01 WS-TALLY PIC 9(4) VALUE 0.
       01 WS-ERR PIC X VALUE 'N'.
       PROCEDURE DIVISION.
       MAIN-PARA.
           ADD WS-A TO WS-B
               ON SIZE ERROR MOVE 'Y' TO WS-ERR
               NOT ON SIZE ERROR MOVE 'N' TO WS-ERR
           END-ADD
           CALL 'SUBPGM' USING WS-A RETURNING WS-RET
               ON OVERFLOW MOVE 'Y' TO WS-ERR
           END-CALL
           STRING WS-OUT1 DELIMITED BY SIZE INTO WS-SRC
               ON OVERFLOW MOVE 'Y' TO WS-ERR
               NOT ON OVERFLOW MOVE 'N' TO WS-ERR
           END-STRING
           UNSTRING WS-SRC DELIMITED BY ','
               INTO WS-OUT1 DELIMITER IN WS-DELIM COUNT IN WS-CNT
                    WS-OUT2
               WITH POINTER WS-PTR
               TALLYING IN WS-TALLY
               ON OVERFLOW MOVE 'Y' TO WS-ERR
           END-UNSTRING
           EXEC SQLIMS
               GU PCB(1)
           END-EXEC
           GOBACK.
"#;
        let stmts = extract_test_stmts(cobol);
        assert_eq!(stmts[0]["type"], "ADD");
        assert_eq!(stmts[0]["onSizeErrorStatements"][0]["type"], "MOVE");
        assert_eq!(stmts[0]["notOnSizeErrorStatements"][0]["type"], "MOVE");

        assert_eq!(stmts[1]["type"], "CALL");
        assert_eq!(stmts[1]["giving"], "WS-RET");
        assert!(stmts[1]["targetFieldIds"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!("WS_L7_WS-RET")));
        assert_eq!(stmts[1]["onOverflowStatements"][0]["type"], "MOVE");

        assert_eq!(stmts[2]["type"], "STRING");
        assert_eq!(stmts[2]["onOverflowStatements"][0]["type"], "MOVE");
        assert_eq!(stmts[2]["notOnOverflowStatements"][0]["type"], "MOVE");

        assert_eq!(stmts[3]["type"], "UNSTRING");
        assert_eq!(stmts[3]["targets"], serde_json::json!(["WS-OUT1", "WS-OUT2"]));
        let unstr_targets = stmts[3]["targetFieldIds"].as_array().unwrap();
        for expected in [
            "WS_L9_WS-OUT1",
            "WS_L10_WS-OUT2",
            "WS_L11_WS-DELIM",
            "WS_L12_WS-CNT",
            "WS_L13_WS-PTR",
            "WS_L14_WS-TALLY",
        ] {
            assert!(
                unstr_targets.contains(&serde_json::json!(expected)),
                "missing {expected} in {unstr_targets:?}"
            );
        }
        assert_eq!(stmts[3]["onOverflowStatements"][0]["type"], "MOVE");

        assert_eq!(stmts[4]["type"], "EXEC_SQLIMS");
        assert_eq!(stmts[4]["subsystem"], "SQLIMS");
        assert!(stmts[4]["rawPayload"]
            .as_str()
            .unwrap()
            .contains("GU PCB(1)"));
    }

    #[test]
    fn lowers_write_rewrite_and_generic_statement_types() {
        let cobol = r#"       IDENTIFICATION DIVISION.
       PROGRAM-ID. IOGENERIC.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 WS-REC PIC X(10).
       01 WS-IN PIC X(10).
       PROCEDURE DIVISION.
       MAIN-PARA.
           WRITE WS-REC FROM WS-IN AFTER ADVANCING 1 LINES
           REWRITE WS-REC FROM WS-IN
           ENABLE INPUT WS-IN WITH KEY WS-REC
           GOBACK.
"#;
        let stmts = extract_test_stmts(cobol);
        assert_eq!(stmts[0]["type"], "WRITE");
        assert_eq!(stmts[0]["record"], "WS-REC");
        assert_eq!(stmts[0]["fromExpr"], "WS-IN");
        assert!(stmts[0].get("expression").is_none());
        assert!(stmts[0].get("file").is_none());
        assert_eq!(stmts[0]["targetFieldIds"], serde_json::json!(["WS_L5_WS-REC"]));
        assert_eq!(stmts[0]["sourceFieldIds"], serde_json::json!(["WS_L6_WS-IN"]));

        assert_eq!(stmts[1]["type"], "REWRITE");
        assert_eq!(stmts[1]["record"], "WS-REC");
        assert_eq!(stmts[1]["fromExpr"], "WS-IN");
        assert_eq!(stmts[1]["targetFieldIds"], serde_json::json!(["WS_L5_WS-REC"]));
        assert_eq!(stmts[1]["sourceFieldIds"], serde_json::json!(["WS_L6_WS-IN"]));

        assert_eq!(stmts[2]["type"], "ENABLE");
    }
}
