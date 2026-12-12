use super::{
    data_extractor::ExtractedDataDivision,
    procedure::{ParagraphAsg, ProcedureDivisionAsg, SectionAsg},
    statement_asg::StatementAsg,
};
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};

const FIGURATIVE_LITERALS: [&str; 15] = [
    "SPACE",
    "SPACES",
    "ZERO",
    "ZEROS",
    "ZEROES",
    "HIGH-VALUE",
    "HIGH-VALUES",
    "LOW-VALUE",
    "LOW-VALUES",
    "QUOTE",
    "QUOTES",
    "NULL",
    "NULLS",
    "TRUE",
    "FALSE",
];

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
    stmt_type: String,
    operation: Option<String>,
    target: Option<String>,
    thru: Option<String>,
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
    file: Option<String>,
    program: Option<String>,
    giving: Option<String>,
    using_parameters: Vec<String>,
    is_inline: bool,
    is_corresponding: bool,
    corresponding_text: Option<String>,
    subsystem: Option<String>,
    raw_payload: Option<String>,
    raw_text: String,
    source_field_ids: Vec<String>,
    target_field_ids: Vec<String>,
    unresolved_fallback_count: usize,
    asg_call_delta: isize,
    condition88_names: Vec<String>,
    literal_values: Vec<String>,
    ref_modifications: Vec<Value>,
    then_statements: Vec<StatementIr>,
    else_statements: Vec<StatementIr>,
    nested_statements: Vec<StatementIr>,
    when_branches: Vec<(Vec<String>, Vec<StatementIr>)>,
    when_other_statements: Vec<StatementIr>,
    invalid_key_statements: Vec<StatementIr>,
    not_invalid_key_statements: Vec<StatementIr>,
    on_exception_statements: Vec<StatementIr>,
    not_on_exception_statements: Vec<StatementIr>,
    at_end_statements: Vec<StatementIr>,
    not_at_end_statements: Vec<StatementIr>,
    location: super::SourceLocation,
}

pub fn extract_procedure_division(
    asg: &ProcedureDivisionAsg,
    data: &ExtractedDataDivision,
) -> ExtractedProcedureDivision {
    let mut using_parameters = Vec::new();
    let mut total_calls = 0usize;
    for up in &asg.using_parameters {
        let fid = resolve_id(&up.name, &data.name_to_id);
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
        .and_then(|g| resolve_id(g, &data.name_to_id));

    let mut cond88_by_name: HashMap<String, (String, String, Vec<String>)> = HashMap::new();
    for f in data
        .working_storage
        .iter()
        .chain(data.linkage.iter())
        .chain(data.local_storage.iter())
    {
        index_cond88(f, &mut cond88_by_name);
    }
    for (_, _, recs) in &data.file_section {
        for f in recs {
            index_cond88(f, &mut cond88_by_name);
        }
    }

    let mut total_statements = 0usize;
    for s in &asg.top_level_statements {
        let mapped = map_statement(s, &data.name_to_id, &cond88_by_name);
        let mut all_nested = Vec::new();
        collect_nested(&mapped, &mut all_nested);
        for n in all_nested {
            total_calls += count_stmt_asg_calls(n, data, &cond88_by_name);
        }
    }
    let mut sections_json = Vec::new();
    for sec in &asg.sections {
        total_statements += sec.statements.len();
        for s in &sec.statements {
            let mapped = map_statement(s, &data.name_to_id, &cond88_by_name);
            let mut all_nested = Vec::new();
            collect_nested(&mapped, &mut all_nested);
            for n in all_nested {
                total_calls += count_stmt_asg_calls(n, data, &cond88_by_name);
            }
        }
        sections_json.push(section_to_json(sec, data, &cond88_by_name));
    }

    type ParaIrEntry = (ParagraphAsg, Vec<StatementIr>, Vec<String>, bool, Option<String>);
    let mut para_ir_list: Vec<ParaIrEntry> = Vec::new();
    let mut para_index_by_name: HashMap<String, usize> = HashMap::new();

    for (idx, p) in asg.paragraphs.iter().enumerate() {
        total_statements += p.statements.len();
        let stmts: Vec<StatementIr> = p
            .statements
            .iter()
            .map(|s| map_statement(s, &data.name_to_id, &cond88_by_name))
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
        para_ir_list.push((p.clone(), stmts, successors, is_terminal, None));
    }

    let mut called_by: Vec<Vec<String>> = vec![Vec::new(); para_ir_list.len()];
    for i in 0..para_ir_list.len() {
        if i + 1 < para_ir_list.len() {
            let is_term_or_goto = para_ir_list[i].3
                || para_ir_list[i].1.last().is_some_and(|last| {
                    last.stmt_type == "GO_TO"
                        && last.target.is_some()
                        && last.depending_on.is_none()
                });
            if !is_term_or_goto {
                para_ir_list[i].4 = Some(para_ir_list[i + 1].0.name.clone());
            }
        }

        let caller_name = para_ir_list[i].0.name.clone();
        let mut all_nested = Vec::new();
        for s in &para_ir_list[i].1 {
            collect_nested(s, &mut all_nested);
        }
        for s in all_nested {
            if s.stmt_type == "PERFORM" {
                if let Some(target) = &s.target {
                    if let Some(thru) = &s.thru {
                        let mut in_range = false;
                        for (j, (cand, _, _, _, _)) in para_ir_list.iter().enumerate() {
                            if cand.name.eq_ignore_ascii_case(target) {
                                in_range = true;
                            }
                            if in_range {
                                if !called_by[j].contains(&caller_name) {
                                    called_by[j].push(caller_name.clone());
                                }
                                if cand.name.eq_ignore_ascii_case(thru) {
                                    break;
                                }
                            }
                        }
                    } else if let Some(&j) = para_index_by_name.get(&target.to_ascii_uppercase()) {
                        if !called_by[j].contains(&caller_name) {
                            called_by[j].push(caller_name.clone());
                        }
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
                    }
                }
            }
        }
    }

    let mut asg_para_calls_map: HashMap<String, Vec<String>> = HashMap::new();
    for i in 0..para_ir_list.len() {
        let mut all_nested = Vec::new();
        for s in &para_ir_list[i].1 {
            collect_nested(s, &mut all_nested);
        }
        for s in all_nested {
            total_calls += count_stmt_asg_calls(s, data, &cond88_by_name);
            if s.stmt_type == "ENTRY" {
                continue;
            }
            if s.stmt_type == "PERFORM" {
                if let Some(target) = &s.target {
                    if let Some(thru) = &s.thru {
                        let call_text = format!("{target}THRU{thru}");
                        if let Some(&j) = para_index_by_name.get(&target.to_ascii_uppercase()) {
                            let tname = para_ir_list[j].0.name.clone();
                            asg_para_calls_map.entry(tname.clone()).or_default().push(tname);
                        }
                        if let Some(&j) = para_index_by_name.get(&thru.to_ascii_uppercase()) {
                            let tname = para_ir_list[j].0.name.clone();
                            asg_para_calls_map.entry(tname.clone()).or_default().push(tname);
                        }
                        let mut in_range = false;
                        for (cand, _, _, _, _) in &para_ir_list {
                            if cand.name.eq_ignore_ascii_case(target) {
                                in_range = true;
                            }
                            if in_range {
                                if !cand.name.eq_ignore_ascii_case(target)
                                    && !cand.name.eq_ignore_ascii_case(thru)
                                {
                                    asg_para_calls_map
                                        .entry(cand.name.clone())
                                        .or_default()
                                        .push(call_text.clone());
                                }
                                if cand.name.eq_ignore_ascii_case(thru) {
                                    break;
                                }
                            }
                        }
                    } else if let Some(&j) = para_index_by_name.get(&target.to_ascii_uppercase()) {
                        let tname = para_ir_list[j].0.name.clone();
                        asg_para_calls_map.entry(tname.clone()).or_default().push(tname);
                    }
                }
            } else if s.stmt_type == "GO_TO" {
                if let Some(t) = &s.target {
                    if let Some(&j) = para_index_by_name.get(&t.to_ascii_uppercase()) {
                        let tname = para_ir_list[j].0.name.clone();
                        asg_para_calls_map.entry(tname.clone()).or_default().push(tname);
                    }
                }
                if let Some(dep) = &s.depending_on {
                    for tok in extract_depending_targets(dep) {
                        if let Some(&j) = para_index_by_name.get(&tok.to_ascii_uppercase()) {
                            let tname = para_ir_list[j].0.name.clone();
                            asg_para_calls_map.entry(tname.clone()).or_default().push(tname);
                        }
                    }
                }
            }
        }
    }

    let mut asg_paragraph_calls = Map::new();
    for (p, _, _, _, _) in &para_ir_list {
        if let Some(calls) = asg_para_calls_map.remove(&p.name) {
            asg_paragraph_calls.insert(p.name.clone(), json!(calls));
        }
    }

    let mut paragraphs_json = Vec::with_capacity(para_ir_list.len());
    for (idx, (p, stmts, successors, is_terminal, fallthrough)) in
        para_ir_list.into_iter().enumerate()
    {
        let mut map = Map::new();
        map.insert("name".into(), json!(p.name));
        if let Some(sec) = p.section_parent {
            map.insert("sectionParent".into(), json!(sec));
        }
        map.insert("location".into(), p.location.to_json());
        if !called_by[idx].is_empty() {
            map.insert("calledBy".into(), json!(called_by[idx]));
        }
        if !successors.is_empty() {
            map.insert("successors".into(), json!(successors));
        }
        if is_terminal {
            map.insert("isTerminal".into(), json!(true));
        }
        if let Some(ft) = fallthrough {
            map.insert("fallthroughSuccessor".into(), json!(ft));
        }
        if !stmts.is_empty() {
            map.insert(
                "statements".into(),
                Value::Array(stmts.iter().map(StatementIr::to_json).collect()),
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

fn count_stmt_asg_calls(
    s: &StatementIr,
    data: &ExtractedDataDivision,
    cond88_by_name: &HashMap<String, (String, String, Vec<String>)>,
) -> usize {
    if s.stmt_type == "ENTRY" {
        return s.using_parameters.len();
    }
    let count_ununique = |text: &str| -> usize {
        let mut per_tok = Vec::new();
        let mut dummy_c = Vec::new();
        let mut dummy_l = Vec::new();
        let fb = add_resolved_field_ids_ununique(
            text,
            &data.name_to_id,
            cond88_by_name,
            &mut per_tok,
            &mut dummy_c,
            &mut dummy_l,
        );
        per_tok.len().saturating_sub(fb)
    };
    if s.stmt_type == "IF" {
        return s.condition.as_deref().map(count_ununique).unwrap_or(0);
    }
    if s.stmt_type == "EVALUATE" {
        let mut total = 0usize;
        for subj in &s.operands {
            total += count_ununique(subj);
        }
        for (conds, _) in &s.when_branches {
            for c in conds {
                total += count_ununique(c);
            }
        }
        return total;
    }
    if s.stmt_type == "PERFORM" {
        let mut total = 0usize;
        if let Some(t) = &s.times_expr {
            total += count_ununique(t);
        }
        if let Some(u) = &s.until_condition {
            total += count_ununique(u);
        }
        if let Some(v) = &s.varying_expr {
            total += count_ununique(v);
        }
        return total;
    }
    let base = (s.source_field_ids.len() + s.target_field_ids.len())
        .saturating_sub(s.unresolved_fallback_count) as isize;
    (base + s.asg_call_delta).max(0) as usize
}

fn index_cond88(
    field: &super::data_extractor::DataFieldIr,
    out: &mut HashMap<String, (String, String, Vec<String>)>,
) {
    for c88 in &field.conditions88 {
        if let Some(cname) = &c88.name {
            out.insert(
                cname.to_ascii_uppercase(),
                (cname.clone(), c88.parent_field_id.clone(), c88.values.clone()),
            );
        }
    }
    for child in &field.children {
        index_cond88(child, out);
    }
}

fn section_to_json(
    sec: &SectionAsg,
    data: &ExtractedDataDivision,
    cond88_by_name: &HashMap<String, (String, String, Vec<String>)>,
) -> Value {
    let mut map = Map::new();
    map.insert("name".into(), json!(sec.name));
    map.insert("location".into(), sec.location.to_json());
    if !sec.statements.is_empty() {
        let stmts: Vec<Value> = sec
            .statements
            .iter()
            .map(|s| map_statement(s, &data.name_to_id, cond88_by_name).to_json())
            .collect();
        map.insert("statements".into(), Value::Array(stmts));
    }
    if !sec.paragraph_names.is_empty() {
        map.insert("paragraphNames".into(), json!(sec.paragraph_names));
    }
    Value::Object(map)
}

fn collect_nested<'a>(stmt: &'a StatementIr, acc: &mut Vec<&'a StatementIr>) {
    acc.push(stmt);
    for s in &stmt.then_statements {
        collect_nested(s, acc);
    }
    for s in &stmt.else_statements {
        collect_nested(s, acc);
    }
    for s in &stmt.nested_statements {
        collect_nested(s, acc);
    }
    for (_, stmts) in &stmt.when_branches {
        for s in stmts {
            collect_nested(s, acc);
        }
    }
    for s in &stmt.when_other_statements {
        collect_nested(s, acc);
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
    name_to_id: &HashMap<String, String>,
    cond88_by_name: &HashMap<String, (String, String, Vec<String>)>,
) -> StatementIr {
    let mut source_field_ids = Vec::new();
    let mut target_field_ids = Vec::new();
    let mut unresolved_fallback_count = 0usize;
    let mut asg_call_delta = 0isize;
    let mut condition88_names = Vec::new();
    let mut literal_values = Vec::new();
    let mut ref_modifications = Vec::new();

    if let Some(from) = &stmt.details.from_expr {
        unresolved_fallback_count += add_resolved_field_ids(from, name_to_id, cond88_by_name, &mut source_field_ids, None, &mut condition88_names, &mut literal_values, true);
        extract_literals(from, &mut literal_values, LiteralMode::Trimmed);
        extract_ref_mods(from, name_to_id, &mut ref_modifications);
    }
    let mut to_target_calls = 0usize;
    for to in &stmt.details.to_targets {
        if stmt.details.to_targets.len() > 1 {
            let mut per_to = Vec::new();
            let mut dummy_c = Vec::new();
            let mut dummy_l = Vec::new();
            let _ = add_resolved_field_ids(to, name_to_id, cond88_by_name, &mut per_to, Some(&mut source_field_ids), &mut dummy_c, &mut dummy_l, true);
            to_target_calls += per_to.len();
        }
        unresolved_fallback_count += add_resolved_field_ids(to, name_to_id, cond88_by_name, &mut target_field_ids, Some(&mut source_field_ids), &mut condition88_names, &mut literal_values, true);
        extract_ref_mods(to, name_to_id, &mut ref_modifications);
    }
    if stmt.details.to_targets.len() > 1 && to_target_calls > target_field_ids.len() {
        asg_call_delta += (to_target_calls - target_field_ids.len()) as isize;
    }
    let mut string_operand_calls = 0usize;
    for op in &stmt.details.operands {
        if stmt.stmt_type == "STRING" {
            let mut per_op = Vec::new();
            let mut dummy_c = Vec::new();
            let mut dummy_l = Vec::new();
            let _ = add_resolved_field_ids(op, name_to_id, cond88_by_name, &mut per_op, None, &mut dummy_c, &mut dummy_l, true);
            string_operand_calls += per_op.len();
        }
        unresolved_fallback_count += add_resolved_field_ids(op, name_to_id, cond88_by_name, &mut source_field_ids, None, &mut condition88_names, &mut literal_values, true);
        let lit_mode = if matches!(stmt.stmt_type.as_str(), "STRING" | "UNSTRING")
            && op.to_ascii_uppercase().starts_with("DELIMITED")
        {
            LiteralMode::UntrimmedOnly
        } else {
            LiteralMode::Trimmed
        };
        extract_literals(op, &mut literal_values, lit_mode);
        extract_ref_mods(op, name_to_id, &mut ref_modifications);
    }
    if stmt.stmt_type == "STRING" && string_operand_calls > source_field_ids.len() {
        asg_call_delta += (string_operand_calls - source_field_ids.len()) as isize;
    }
    for t in &stmt.details.targets {
        if stmt.stmt_type == "SET" {
            let mut dummy_cond = Vec::new();
            let mut dummy_lit = Vec::new();
            let prev_len = target_field_ids.len();
            unresolved_fallback_count += add_resolved_field_ids(t, name_to_id, cond88_by_name, &mut target_field_ids, Some(&mut source_field_ids), &mut dummy_cond, &mut dummy_lit, false);
            if !dummy_cond.is_empty() {
                asg_call_delta -= (target_field_ids.len() - prev_len) as isize;
            }
        } else if stmt.stmt_type != "ENTRY" {
            if matches!(stmt.stmt_type.as_str(), "ADD" | "DIVIDE") && !stmt.details.is_giving {
                let prev_src = source_field_ids.len();
                unresolved_fallback_count += add_resolved_field_ids(t, name_to_id, cond88_by_name, &mut source_field_ids, None, &mut condition88_names, &mut literal_values, true);
                asg_call_delta -= (source_field_ids.len() - prev_src) as isize;
            }
            unresolved_fallback_count += add_resolved_field_ids(t, name_to_id, cond88_by_name, &mut target_field_ids, Some(&mut source_field_ids), &mut condition88_names, &mut literal_values, true);
            extract_ref_mods(t, name_to_id, &mut ref_modifications);
        }
    }
    if let Some(rem) = &stmt.details.remainder {
        unresolved_fallback_count += add_resolved_field_ids(rem, name_to_id, cond88_by_name, &mut target_field_ids, Some(&mut source_field_ids), &mut condition88_names, &mut literal_values, true);
    }
    if let Some(cond) = &stmt.details.condition {
        unresolved_fallback_count += add_resolved_field_ids(cond, name_to_id, cond88_by_name, &mut source_field_ids, None, &mut condition88_names, &mut literal_values, true);
        extract_literals(
            cond,
            &mut literal_values,
            if stmt.stmt_type == "IF" {
                LiteralMode::KeepBoth
            } else {
                LiteralMode::Trimmed
            },
        );
        extract_ref_mods(cond, name_to_id, &mut ref_modifications);
    }
    if let Some(times) = &stmt.details.times_expr {
        unresolved_fallback_count += add_resolved_field_ids(times, name_to_id, cond88_by_name, &mut source_field_ids, None, &mut condition88_names, &mut literal_values, true);
    }
    if let Some(until) = &stmt.details.until_condition {
        unresolved_fallback_count += add_resolved_field_ids(until, name_to_id, cond88_by_name, &mut source_field_ids, None, &mut condition88_names, &mut literal_values, true);
        extract_literals(until, &mut literal_values, LiteralMode::Trimmed);
    }
    if let Some(varying) = &stmt.details.varying_expr {
        unresolved_fallback_count += add_resolved_field_ids(varying, name_to_id, cond88_by_name, &mut source_field_ids, None, &mut condition88_names, &mut literal_values, true);
    }
    if let Some(dep) = &stmt.details.depending_on {
        unresolved_fallback_count += add_resolved_field_ids(dep, name_to_id, cond88_by_name, &mut source_field_ids, None, &mut condition88_names, &mut literal_values, true);
    }
    if let Some(expr) = &stmt.details.expression {
        if stmt.stmt_type == "ACCEPT" {
            unresolved_fallback_count += add_resolved_field_ids(expr, name_to_id, cond88_by_name, &mut target_field_ids, Some(&mut source_field_ids), &mut condition88_names, &mut literal_values, true);
        } else if !matches!(stmt.stmt_type.as_str(), "SET" | "STRING" | "UNSTRING" | "ADD" | "DIVIDE") {
            unresolved_fallback_count += add_resolved_field_ids(expr, name_to_id, cond88_by_name, &mut source_field_ids, None, &mut condition88_names, &mut literal_values, true);
            asg_call_delta += count_length_of_calls(expr, name_to_id) as isize;
            extract_literals(expr, &mut literal_values, LiteralMode::Trimmed);
            extract_ref_mods(expr, name_to_id, &mut ref_modifications);
        }
    }
    for branch in &stmt.details.when_branches {
        for c in &branch.conditions {
            unresolved_fallback_count += add_resolved_field_ids(c, name_to_id, cond88_by_name, &mut source_field_ids, None, &mut condition88_names, &mut literal_values, true);
            extract_literals(c, &mut literal_values, LiteralMode::KeepBoth);
            extract_ref_mods(c, name_to_id, &mut ref_modifications);
        }
    }

    StatementIr {
        stmt_type: stmt.stmt_type.clone(),
        operation: stmt.details.operation.clone(),
        target: stmt.details.target.clone(),
        thru: stmt.details.thru.clone(),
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
        file: stmt.details.file.clone(),
        program: stmt.details.program.clone(),
        giving: stmt.details.giving.clone(),
        using_parameters: stmt.details.using_parameters.clone(),
        is_inline: stmt.details.is_inline,
        is_corresponding: stmt.details.is_corresponding,
        corresponding_text: stmt.details.corresponding_text.clone(),
        subsystem: stmt.details.subsystem.clone(),
        raw_payload: stmt.details.raw_payload.clone(),
        raw_text: stmt.raw_text.clone(),
        source_field_ids,
        target_field_ids,
        unresolved_fallback_count,
        asg_call_delta,
        condition88_names,
        literal_values,
        ref_modifications,
        then_statements: stmt
            .details
            .then_statements
            .iter()
            .map(|s| map_statement(s, name_to_id, cond88_by_name))
            .collect(),
        else_statements: stmt
            .details
            .else_statements
            .iter()
            .map(|s| map_statement(s, name_to_id, cond88_by_name))
            .collect(),
        nested_statements: stmt
            .details
            .nested_statements
            .iter()
            .map(|s| map_statement(s, name_to_id, cond88_by_name))
            .collect(),
        when_branches: stmt
            .details
            .when_branches
            .iter()
            .map(|b| {
                (
                    b.conditions.clone(),
                    b.statements
                        .iter()
                        .map(|s| map_statement(s, name_to_id, cond88_by_name))
                        .collect(),
                )
            })
            .collect(),
        when_other_statements: stmt
            .details
            .when_other_statements
            .iter()
            .map(|s| map_statement(s, name_to_id, cond88_by_name))
            .collect(),
        invalid_key_statements: stmt
            .details
            .invalid_key_statements
            .iter()
            .map(|s| map_statement(s, name_to_id, cond88_by_name))
            .collect(),
        not_invalid_key_statements: stmt
            .details
            .not_invalid_key_statements
            .iter()
            .map(|s| map_statement(s, name_to_id, cond88_by_name))
            .collect(),
        on_exception_statements: stmt
            .details
            .on_exception_statements
            .iter()
            .map(|s| map_statement(s, name_to_id, cond88_by_name))
            .collect(),
        not_on_exception_statements: stmt
            .details
            .not_on_exception_statements
            .iter()
            .map(|s| map_statement(s, name_to_id, cond88_by_name))
            .collect(),
        at_end_statements: stmt
            .details
            .at_end_statements
            .iter()
            .map(|s| map_statement(s, name_to_id, cond88_by_name))
            .collect(),
        not_at_end_statements: stmt
            .details
            .not_at_end_statements
            .iter()
            .map(|s| map_statement(s, name_to_id, cond88_by_name))
            .collect(),
        location: stmt.location.clone(),
    }
}

fn resolve_id(expr: &str, name_to_id: &HashMap<String, String>) -> Option<String> {
    let words: Vec<&str> = expr.split_whitespace().collect();
    if words.len() >= 3
        && words
            .iter()
            .skip(1)
            .step_by(2)
            .all(|w| w.eq_ignore_ascii_case("OF") || w.eq_ignore_ascii_case("IN"))
    {
        let mut chain: Vec<&str> = words.iter().step_by(2).copied().collect();
        chain.reverse();
        let qualified = chain.join(".").to_ascii_uppercase();
        if let Some(id) = name_to_id.get(&qualified) {
            return Some(id.clone());
        }
        let suffix = format!(".{qualified}");
        let mut matches = name_to_id
            .iter()
            .filter(|(k, _)| k.ends_with(&suffix))
            .map(|(_, v)| v);
        if let Some(first) = matches.next() {
            if matches.next().is_none() {
                return Some(first.clone());
            }
        }
    }
    let clean = expr.trim().to_ascii_uppercase();
    name_to_id.get(&clean).cloned()
}

fn strip_quoted_literals(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < bytes.len() {
        let q = bytes[i];
        if q == b'\'' || q == b'"' {
            i += 1;
            while i < bytes.len() {
                if bytes[i] == q {
                    if i + 1 < bytes.len() && bytes[i + 1] == q {
                        i += 2;
                        continue;
                    }
                    i += 1;
                    break;
                }
                i += 1;
            }
            out.push(' ');
        } else {
            let ch = text[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out
}

fn add_resolved_field_ids_ununique(
    text: &str,
    name_to_id: &HashMap<String, String>,
    cond88_by_name: &HashMap<String, (String, String, Vec<String>)>,
    out: &mut Vec<String>,
    cond88_out: &mut Vec<String>,
    literals_out: &mut Vec<String>,
) -> usize {
    add_resolved_field_ids_impl(
        text,
        name_to_id,
        cond88_by_name,
        out,
        None,
        cond88_out,
        literals_out,
        true,
        false,
        false,
    )
}

#[allow(clippy::too_many_arguments)]
fn add_resolved_field_ids(
    text: &str,
    name_to_id: &HashMap<String, String>,
    cond88_by_name: &HashMap<String, (String, String, Vec<String>)>,
    out: &mut Vec<String>,
    subscript_out: Option<&mut Vec<String>>,
    cond88_out: &mut Vec<String>,
    literals_out: &mut Vec<String>,
    include_chain_qualifiers: bool,
) -> usize {
    add_resolved_field_ids_impl(
        text,
        name_to_id,
        cond88_by_name,
        out,
        subscript_out,
        cond88_out,
        literals_out,
        include_chain_qualifiers,
        true,
        true,
    )
}

#[allow(clippy::too_many_arguments)]
fn add_resolved_field_ids_impl(
    text: &str,
    name_to_id: &HashMap<String, String>,
    cond88_by_name: &HashMap<String, (String, String, Vec<String>)>,
    out: &mut Vec<String>,
    mut subscript_out: Option<&mut Vec<String>>,
    cond88_out: &mut Vec<String>,
    literals_out: &mut Vec<String>,
    include_chain_qualifiers: bool,
    dedup: bool,
    include_88: bool,
) -> usize {
    let stripped = strip_function_calls(&strip_quoted_literals(text));
    let mut fallback_count = 0usize;
    let mut seen: HashSet<String> = out.iter().cloned().collect();
    // 1. Resolve qualified chains `<name> (OF|IN <qual>)+` first
    let words: Vec<&str> = stripped.split_whitespace().collect();
    let mut skip_indices = HashSet::new();
    let mut i = 0;
    while i < words.len() {
        if i + 2 < words.len()
            && (words[i + 1].eq_ignore_ascii_case("OF") || words[i + 1].eq_ignore_ascii_case("IN"))
        {
            let mut chain = vec![words[i]];
            skip_indices.insert(i);
            let mut j = i + 1;
            while j + 1 < words.len()
                && (words[j].eq_ignore_ascii_case("OF") || words[j].eq_ignore_ascii_case("IN"))
            {
                skip_indices.insert(j);
                skip_indices.insert(j + 1);
                chain.push(words[j + 1].trim_end_matches(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_'));
                j += 2;
            }
            let head_upper = chain[0].to_ascii_uppercase();
            if let Some((cname, parent_id, vals)) = cond88_by_name.get(&head_upper) {
                if !cond88_out.contains(cname) {
                    cond88_out.push(cname.clone());
                }
                if include_88 && (!dedup || seen.insert(parent_id.clone())) {
                    out.push(parent_id.clone());
                }
                for v in vals {
                    if !literals_out.contains(v) {
                        literals_out.push(v.clone());
                    }
                }
                if include_chain_qualifiers {
                    for q in &chain[1..] {
                        if let Some(qid) = name_to_id.get(&q.to_ascii_uppercase()) {
                            if !dedup || seen.insert(qid.clone()) {
                                out.push(qid.clone());
                            }
                        }
                    }
                }
            } else {
                let expr = chain.join(" OF ");
                if let Some(id) = resolve_id(&expr, name_to_id) {
                    if !dedup || seen.insert(id.clone()) {
                        out.push(id);
                    }
                    let followed_by_refmod = !dedup
                        && words
                            .get(j)
                            .is_some_and(|w| w.starts_with('(') && w.contains(':'));
                    if chain.len() >= 3 || followed_by_refmod {
                        fallback_count += 1;
                    }
                } else if let Some(id) = name_to_id.get(&head_upper) {
                    if !dedup || seen.insert(id.clone()) {
                        out.push(id.clone());
                        fallback_count += 1;
                    }
                }
            }
            i = j;
            continue;
        }
        i += 1;
    }

    let mut skip_next_func = false;
    for (idx, word) in words.iter().enumerate() {
        if skip_indices.contains(&idx) {
            continue;
        }
        if skip_next_func {
            skip_next_func = false;
            continue;
        }
        if word.eq_ignore_ascii_case("FUNCTION") {
            skip_next_func = true;
            continue;
        }
        let mut ordered_tokens: Vec<(&str, bool)> = Vec::new();
        if let (Some(open), Some(close)) = (word.find('('), word.rfind(')')) {
            if open < close {
                let inner = &word[open + 1..close];
                let base = &word[..open];
                let tail = &word[close + 1..];
                for t in inner.split(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_') {
                    if !t.is_empty() {
                        ordered_tokens.push((t, true));
                    }
                }
                for t in base.split(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_') {
                    if !t.is_empty() {
                        ordered_tokens.push((t, false));
                    }
                }
                for t in tail.split(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_') {
                    if !t.is_empty() {
                        ordered_tokens.push((t, false));
                    }
                }
            }
        }
        if ordered_tokens.is_empty() {
            for t in word.split(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_') {
                if !t.is_empty() {
                    ordered_tokens.push((t, false));
                }
            }
        }
        for (token, is_subscript) in ordered_tokens {
            let upper = token.to_ascii_uppercase();
            if FIGURATIVE_LITERALS.contains(&upper.as_str()) {
                continue;
            }
            if is_subscript {
                if let Some(sub_vec) = subscript_out.as_deref_mut() {
                    if let Some(id) = name_to_id.get(&upper) {
                        if !sub_vec.contains(id) {
                            sub_vec.push(id.clone());
                        }
                    }
                    continue;
                }
            }
            if let Some((cname, parent_id, vals)) = cond88_by_name.get(&upper) {
                if !cond88_out.contains(cname) {
                    cond88_out.push(cname.clone());
                }
                if include_88 && (!dedup || seen.insert(parent_id.clone())) {
                    out.push(parent_id.clone());
                }
                for v in vals {
                    if !literals_out.contains(v) {
                        literals_out.push(v.clone());
                    }
                }
            } else if let Some(id) = name_to_id.get(&upper) {
                if !dedup || seen.insert(id.clone()) {
                    out.push(id.clone());
                }
            }
        }
    }
    fallback_count
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LiteralMode {
    Trimmed,
    KeepBoth,
    UntrimmedOnly,
}

fn count_length_of_calls(text: &str, name_to_id: &HashMap<String, String>) -> usize {
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut count = 0usize;
    let mut i = 0usize;
    while i + 2 < words.len() {
        if words[i].eq_ignore_ascii_case("LENGTH") && words[i + 1].eq_ignore_ascii_case("OF") {
            let target = words[i + 2]
                .trim_end_matches(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_')
                .to_ascii_uppercase();
            if name_to_id.contains_key(&target) {
                count += 1;
            }
            i += 3;
            continue;
        }
        i += 1;
    }
    count
}

fn strip_function_calls(text: &str) -> String {
    let upper = text.to_ascii_uppercase();
    let bytes = upper.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut i = 0usize;
    while i < bytes.len() {
        let is_word_start = i == 0 || (!bytes[i - 1].is_ascii_alphanumeric() && bytes[i - 1] != b'-' && bytes[i - 1] != b'_');
        if is_word_start && upper[i..].starts_with("FUNCTION") {
            let after_kw = i + 8;
            if after_kw < bytes.len() && bytes[after_kw].is_ascii_whitespace() {
                let mut j = after_kw;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'-' || bytes[j] == b'_') {
                    j += 1;
                }
                let mut k = j;
                while k < bytes.len() && bytes[k].is_ascii_whitespace() {
                    k += 1;
                }
                if k < bytes.len() && bytes[k] == b'(' {
                    let mut depth = 0usize;
                    while k < bytes.len() {
                        if bytes[k] == b'(' {
                            depth += 1;
                        } else if bytes[k] == b')' {
                            depth -= 1;
                            if depth == 0 {
                                k += 1;
                                break;
                            }
                        }
                        k += 1;
                    }
                    out.push(' ');
                    i = k;
                    continue;
                }
                out.push(' ');
                i = j;
                continue;
            }
        }
        let ch = text[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn extract_literals(text: &str, out: &mut Vec<String>, mode: LiteralMode) {
    let cleaned = strip_function_calls(text);
    let text = cleaned.as_str();
    let bytes = text.as_bytes();
    let mut pass2_paren_tokens: Vec<String> = Vec::new();
    let mut scan_unquoted = |slice: &str, out: &mut Vec<String>| {
        for tok in slice.split(|c: char| !c.is_ascii_alphanumeric() && c != '.' && c != '+' && c != '-' && c != '_' && c != '(' && c != ')' && c != ':') {
            let t = tok.trim();
            if t.is_empty() {
                continue;
            }
            let up = t.to_ascii_uppercase();
            if (up.starts_with("DFHRESP(") || up.starts_with("DFHVALUE(")) && up.ends_with(')') {
                if !out.iter().any(|v| v == &up) {
                    out.push(up);
                }
                continue;
            }
            let inner_t = if t.starts_with('(') || (t.ends_with(')') && !t.contains('(')) {
                t.trim_matches(|c| c == '(' || c == ')')
            } else {
                t
            };
            let inner_up = inner_t.to_ascii_uppercase();
            if !inner_t.is_empty() && FIGURATIVE_LITERALS.contains(&inner_up.as_str()) {
                if !out.iter().any(|v| v == &inner_up) {
                    out.push(inner_up);
                }
            } else if !inner_t.is_empty() && is_numeric_literal(inner_t) {
                if !out.iter().any(|v| v == inner_t) {
                    out.push(inner_t.to_owned());
                }
            } else if mode == LiteralMode::KeepBoth && (t.contains('(') || t.contains(')')) {
                pass2_paren_tokens.push(t.to_owned());
            }
        }
    };

    let mut seg_start = 0usize;
    let mut i = 0;
    while i < bytes.len() {
        let q = bytes[i];
        if q == b'\'' || q == b'"' {
            if i > seg_start {
                scan_unquoted(&text[seg_start..i], out);
            }
            i += 1;
            let start = i;
            while i < bytes.len() {
                if bytes[i] == q {
                    if i + 1 < bytes.len() && bytes[i + 1] == q {
                        i += 2;
                        continue;
                    }
                    let raw_lit = text[start..i].replace("''", "'").replace("\"\"", "\"");
                    let trimmed_lit = raw_lit.trim().to_owned();
                    if mode == LiteralMode::UntrimmedOnly {
                        if !out.iter().any(|v| v == &raw_lit) {
                            out.push(raw_lit);
                        }
                    } else {
                        if !out.iter().any(|v| v == &trimmed_lit) {
                            out.push(trimmed_lit.clone());
                        }
                        if mode == LiteralMode::KeepBoth && raw_lit != trimmed_lit && !out.iter().any(|v| v == &raw_lit) {
                            out.push(raw_lit);
                        }
                    }
                    i += 1;
                    break;
                }
                i += 1;
            }
            seg_start = i;
        } else {
            let ch = text[i..].chars().next().unwrap();
            i += ch.len_utf8();
        }
    }
    if seg_start < bytes.len() {
        scan_unquoted(&text[seg_start..], out);
    }
    for tok in pass2_paren_tokens {
        for sub in tok.split(['(', ')', ':']) {
            let sub = sub.trim();
            if sub.is_empty() {
                continue;
            }
            let sub_up = sub.to_ascii_uppercase();
            if FIGURATIVE_LITERALS.contains(&sub_up.as_str()) {
                if !out.iter().any(|v| v == &sub_up) {
                    out.push(sub_up);
                }
            } else if is_numeric_literal(sub) && !out.iter().any(|v| v == sub) {
                out.push(sub.to_owned());
            }
        }
    }
}

fn extract_ref_mods(text: &str, name_to_id: &HashMap<String, String>, out: &mut Vec<Value>) {
    let stripped = strip_function_calls(&strip_quoted_literals(text));
    let bytes = stripped.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'(' {
            if let Some(rel_close) = stripped[i..].find(')') {
                let inner = &stripped[i + 1..i + rel_close];
                if !inner.contains('(') {
                    if let Some((off, len)) = inner.split_once(':') {
                        let before = stripped[..i].trim_end();
                        let words: Vec<&str> = before.split_whitespace().collect();
                        let mut chain_start = words.len().saturating_sub(1);
                        while chain_start >= 2
                            && (words[chain_start - 1].eq_ignore_ascii_case("OF")
                                || words[chain_start - 1].eq_ignore_ascii_case("IN"))
                        {
                            chain_start -= 2;
                        }
                        let raw_name = words[chain_start..].join(" ");
                        let clean_name = raw_name
                            .trim_start_matches(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_');
                        let name_no_spaces: String = clean_name
                            .chars()
                            .filter(|c| !c.is_ascii_whitespace())
                            .collect();
                        if !clean_name.is_empty() {
                            let head_upper = clean_name
                                .split_whitespace()
                                .next()
                                .unwrap_or("")
                                .to_ascii_uppercase();
                            let fid = resolve_id(clean_name, name_to_id)
                                .or_else(|| name_to_id.get(&head_upper).cloned());
                            let mut obj = Map::new();
                            if let Some(id) = fid {
                                obj.insert("fieldId".into(), json!(id));
                            }
                            obj.insert("fieldName".into(), json!(name_no_spaces));
                            obj.insert("offsetExpr".into(), json!(off.trim()));
                            obj.insert("lengthExpr".into(), json!(len.trim()));
                            let val = Value::Object(obj);
                            if !out.contains(&val) {
                                out.push(val);
                            }
                        }
                    }
                    i += rel_close + 1;
                    continue;
                }
            }
        }
        i += 1;
    }
}

fn is_numeric_literal(s: &str) -> bool {
    let s = s.strip_prefix('+').or_else(|| s.strip_prefix('-')).unwrap_or(s);
    if s.is_empty() {
        return false;
    }
    if let Some((int_p, dec_p)) = s.split_once('.') {
        !dec_p.is_empty()
            && dec_p.bytes().all(|b| b.is_ascii_digit())
            && int_p.bytes().all(|b| b.is_ascii_digit())
    } else {
        s.bytes().all(|b| b.is_ascii_digit())
    }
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
            && !matches!(self.stmt_type.as_str(), "SET" | "STRING" | "UNSTRING" | "ADD" | "DIVIDE")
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
        if !self.targets.is_empty() {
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
        if let Some(v) = &self.file {
            map.insert("file".into(), json!(v));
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
        if !self.then_statements.is_empty() {
            map.insert(
                "thenStatements".into(),
                Value::Array(self.then_statements.iter().map(StatementIr::to_json).collect()),
            );
        }
        if !self.else_statements.is_empty() {
            map.insert(
                "elseStatements".into(),
                Value::Array(self.else_statements.iter().map(StatementIr::to_json).collect()),
            );
        }
        if !self.nested_statements.is_empty() {
            map.insert(
                "nestedStatements".into(),
                Value::Array(
                    self.nested_statements
                        .iter()
                        .map(StatementIr::to_json)
                        .collect(),
                ),
            );
        }
        if !self.when_branches.is_empty() {
            let branches: Vec<Value> = self
                .when_branches
                .iter()
                .map(|(conds, stmts)| {
                    let mut m = Map::new();
                    if !conds.is_empty() {
                        m.insert("conditions".into(), json!(conds));
                    }
                    if !stmts.is_empty() {
                        m.insert(
                            "statements".into(),
                            Value::Array(stmts.iter().map(StatementIr::to_json).collect()),
                        );
                    }
                    Value::Object(m)
                })
                .collect();
            map.insert("whenBranches".into(), Value::Array(branches));
        }
        if !self.when_other_statements.is_empty() {
            map.insert(
                "whenOtherStatements".into(),
                Value::Array(
                    self.when_other_statements
                        .iter()
                        .map(StatementIr::to_json)
                        .collect(),
                ),
            );
        }
        if !self.invalid_key_statements.is_empty() {
            map.insert(
                "invalidKeyStatements".into(),
                Value::Array(
                    self.invalid_key_statements
                        .iter()
                        .map(StatementIr::to_json)
                        .collect(),
                ),
            );
        }
        if !self.not_invalid_key_statements.is_empty() {
            map.insert(
                "notInvalidKeyStatements".into(),
                Value::Array(
                    self.not_invalid_key_statements
                        .iter()
                        .map(StatementIr::to_json)
                        .collect(),
                ),
            );
        }
        if !self.on_exception_statements.is_empty() {
            map.insert(
                "onExceptionStatements".into(),
                Value::Array(
                    self.on_exception_statements
                        .iter()
                        .map(StatementIr::to_json)
                        .collect(),
                ),
            );
        }
        if !self.not_on_exception_statements.is_empty() {
            map.insert(
                "notOnExceptionStatements".into(),
                Value::Array(
                    self.not_on_exception_statements
                        .iter()
                        .map(StatementIr::to_json)
                        .collect(),
                ),
            );
        }
        if !self.at_end_statements.is_empty() {
            map.insert(
                "atEndStatements".into(),
                Value::Array(
                    self.at_end_statements
                        .iter()
                        .map(StatementIr::to_json)
                        .collect(),
                ),
            );
        }
        if !self.not_at_end_statements.is_empty() {
            map.insert(
                "notAtEndStatements".into(),
                Value::Array(
                    self.not_at_end_statements
                        .iter()
                        .map(StatementIr::to_json)
                        .collect(),
                ),
            );
        }
        Value::Object(map)
    }
}
