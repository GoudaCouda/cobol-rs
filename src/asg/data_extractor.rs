use super::{
    data::{DataDivisionAsg, DataEntryId, DataEntryKind},
    SourceLocation,
};
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug)]
pub struct Condition88Ir {
    pub id: String,
    pub parent_field_id: String,
    pub name: Option<String>,
    pub values: Vec<String>,
    pub value_intervals: Vec<(String, Option<String>)>,
    pub location: SourceLocation,
}

#[derive(Clone, Debug)]
struct FieldLayoutInfo {
    id: String,
    byte_offset: i64,
    relative_offset: i64,
    byte_length: i64,
}

#[derive(Clone, Debug)]
pub struct DataFieldIr {
    pub id: String,
    pub qualified_name: String,
    pub copybook_field_id: Option<String>,
    pub level: u8,
    pub name: String,
    pub pic: Option<String>,
    pub integer_digits: Option<u32>,
    pub scale_digits: Option<u32>,
    pub is_signed: bool,
    pub usage: String,
    pub value: Option<String>,
    pub redefines: Option<String>,
    pub renames_from: Option<String>,
    pub renames_from_field_id: Option<String>,
    pub renames_thru: Option<String>,
    pub renames_thru_field_id: Option<String>,
    pub logical_type: String,
    pub byte_offset: i64,
    pub relative_offset: i64,
    pub byte_length: i64,
    pub element_byte_length: i64,
    pub occurs_min: Option<u32>,
    pub occurs_max: Option<u32>,
    pub depending_on: Option<String>,
    pub indexed_by: Vec<String>,
    pub is_filler: bool,
    pub is_justified: bool,
    pub is_blank_when_zero: bool,
    pub is_synchronized: bool,
    pub is_sign_separate: bool,
    pub conditions88: Vec<Condition88Ir>,
    pub children: Vec<DataFieldIr>,
    pub location: SourceLocation,
}

#[derive(Clone, Debug)]
pub struct SqlBlockIr {
    pub raw_sql: String,
    pub section: String,
    pub location: SourceLocation,
}

pub struct ExtractedDataDivision {
    pub working_storage: Vec<DataFieldIr>,
    pub linkage: Vec<DataFieldIr>,
    pub local_storage: Vec<DataFieldIr>,
    pub file_section: Vec<(String, SourceLocation, Vec<DataFieldIr>)>,
    pub sql_declarations: Vec<SqlBlockIr>,
    pub working_storage_bytes: i64,
    pub name_to_id: HashMap<String, String>,
    pub symbol_table: super::symbols::SymbolTable,
}

fn sanitize_id_part(raw: &str) -> String {
    raw.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

pub fn extract_data_division(
    asg: &DataDivisionAsg,
    primary_source_file: &str,
) -> ExtractedDataDivision {
    let mut sql_declarations = Vec::new();
    let mut symbol_table = super::symbols::SymbolTable::new();
    let mut name_to_id = HashMap::new();

    let mut working_storage = map_roots(
        asg,
        &asg.working_storage_roots,
        "WORKING_STORAGE",
        &mut sql_declarations,
    );
    let working_storage_bytes = compute_memory_layout(
        &mut working_storage,
        "WS",
        true,
        primary_source_file,
        &mut symbol_table,
        &mut name_to_id,
    );

    let mut linkage = map_roots(asg, &asg.linkage_roots, "LINKAGE", &mut sql_declarations);
    compute_memory_layout(
        &mut linkage,
        "LK",
        false,
        primary_source_file,
        &mut symbol_table,
        &mut name_to_id,
    );

    let mut local_storage = map_roots(
        asg,
        &asg.local_storage_roots,
        "LOCAL_STORAGE",
        &mut sql_declarations,
    );
    compute_memory_layout(
        &mut local_storage,
        "LS",
        true,
        primary_source_file,
        &mut symbol_table,
        &mut name_to_id,
    );

    let mut file_section = Vec::new();
    for fd in &asg.file_descriptions {
        let mut records = map_roots(asg, &fd.roots, "FILE_SECTION", &mut sql_declarations);
        let clean_fd = sanitize_id_part(&fd.name);
        compute_memory_layout(
            &mut records,
            &format!("FD_{clean_fd}"),
            false,
            primary_source_file,
            &mut symbol_table,
            &mut name_to_id,
        );
        file_section.push((fd.name.clone(), fd.location.clone(), records));
    }

    ExtractedDataDivision {
        working_storage,
        linkage,
        local_storage,
        file_section,
        sql_declarations,
        working_storage_bytes,
        name_to_id,
        symbol_table,
    }
}

fn map_roots(
    asg: &DataDivisionAsg,
    roots: &[DataEntryId],
    section_name: &str,
    sql_declarations: &mut Vec<SqlBlockIr>,
) -> Vec<DataFieldIr> {
    let mut out = Vec::new();
    for &id in roots {
        if let Some(field) = map_data_field(asg, id, None, section_name, sql_declarations) {
            out.push(field);
        }
    }
    out
}

fn map_data_field(
    asg: &DataDivisionAsg,
    id: DataEntryId,
    parent_usage: Option<&str>,
    section_name: &str,
    sql_declarations: &mut Vec<SqlBlockIr>,
) -> Option<DataFieldIr> {
    let entry = &asg.entries[id.0];
    match &entry.kind {
        DataEntryKind::ExecSql(sql) => {
            sql_declarations.push(SqlBlockIr {
                raw_sql: sql.raw_sql.clone(),
                section: section_name.to_owned(),
                location: entry.location.clone(),
            });
            None
        }
        DataEntryKind::Condition88(_) => None,
        DataEntryKind::Rename(ren) => Some(DataFieldIr {
            id: String::new(),
            qualified_name: String::new(),
            copybook_field_id: None,
            level: 66,
            name: entry.name.clone().unwrap_or_else(|| "FILLER".to_owned()),
            pic: None,
            integer_digits: None,
            scale_digits: None,
            is_signed: false,
            usage: parent_usage.unwrap_or("DISPLAY").to_owned(),
            value: None,
            redefines: None,
            renames_from: ren.from.clone(),
            renames_from_field_id: None,
            renames_thru: ren.thru.clone(),
            renames_thru_field_id: None,
            logical_type: String::new(),
            byte_offset: 0,
            relative_offset: 0,
            byte_length: 0,
            element_byte_length: 0,
            occurs_min: None,
            occurs_max: None,
            depending_on: None,
            indexed_by: Vec::new(),
            is_filler: false,
            is_justified: false,
            is_blank_when_zero: false,
            is_synchronized: false,
            is_sign_separate: false,
            conditions88: Vec::new(),
            children: Vec::new(),
            location: entry.location.clone(),
        }),
        DataEntryKind::Group(g) => {
            let usage = g
                .usage
                .as_deref()
                .or(parent_usage)
                .unwrap_or("DISPLAY")
                .to_owned();
            let mut conditions88 = Vec::new();
            let mut children = Vec::new();
            for &child_id in &g.children {
                let child = &asg.entries[child_id.0];
                if let DataEntryKind::Condition88(c88) = &child.kind {
                    conditions88.push(Condition88Ir {
                        id: String::new(),
                        parent_field_id: String::new(),
                        name: child.name.clone(),
                        values: c88.intervals.iter().map(|i| i.raw.clone()).collect(),
                        value_intervals: c88
                            .intervals
                            .iter()
                            .map(|i| (i.from.clone(), i.thru.clone()))
                            .collect(),
                        location: child.location.clone(),
                    });
                } else if let Some(child_ir) =
                    map_data_field(asg, child_id, Some(&usage), section_name, sql_declarations)
                {
                    children.push(child_ir);
                }
            }
            Some(DataFieldIr {
                id: String::new(),
                qualified_name: String::new(),
                copybook_field_id: None,
                level: entry.level.unwrap_or(1),
                name: entry.name.clone().unwrap_or_else(|| "FILLER".to_owned()),
                pic: g.pic.clone(),
                integer_digits: None,
                scale_digits: None,
                is_signed: false,
                usage,
                value: g.value.clone(),
                redefines: g.redefines.clone(),
                renames_from: None,
                renames_from_field_id: None,
                renames_thru: None,
                renames_thru_field_id: None,
                logical_type: String::new(),
                byte_offset: 0,
                relative_offset: 0,
                byte_length: 0,
                element_byte_length: 0,
                occurs_min: g.occurs.as_ref().and_then(|o| o.min),
                occurs_max: g.occurs.as_ref().and_then(|o| o.max),
                depending_on: g.occurs.as_ref().and_then(|o| o.depending_on.clone()),
                indexed_by: g
                    .occurs
                    .as_ref()
                    .map(|o| o.indexed_by.clone())
                    .unwrap_or_default(),
                is_filler: g.is_filler,
                is_justified: g.is_justified,
                is_blank_when_zero: g.is_blank_when_zero,
                is_synchronized: g.is_synchronized,
                is_sign_separate: g.is_sign_separate,
                conditions88,
                children,
                location: entry.location.clone(),
            })
        }
    }
}

fn compute_memory_layout(
    roots: &mut [DataFieldIr],
    section_prefix: &str,
    sequential_roots: bool,
    primary_source_file: &str,
    symbol_table: &mut super::symbols::SymbolTable,
    name_to_id: &mut HashMap<String, String>,
) -> i64 {
    let mut allocated_ids = HashSet::new();
    let mut name_info: HashMap<String, FieldLayoutInfo> = HashMap::new();
    let mut ancestors = Vec::new();

    for root in roots.iter_mut() {
        build_paths_and_lengths(
            root,
            section_prefix,
            None,
            &mut ancestors,
            primary_source_file,
            &mut allocated_ids,
            symbol_table,
            name_to_id,
        );
    }

    let mut running_section_offset: i64 = 0;
    for i in 0..roots.len() {
        if is_renames(&roots[i]) {
            continue;
        }
        let mut root_base_offset: i64 = 0;
        if let Some(target_name) = roots[i].redefines.clone() {
            if let Some(target_offset) =
                find_preceding_sibling_offset(&roots[..i], &target_name).or_else(|| {
                    resolve_from_name_info(&roots[i], &target_name, &name_info)
                        .map(|v| v.byte_offset)
                })
            {
                root_base_offset = target_offset;
            }
        } else if sequential_roots {
            root_base_offset = running_section_offset;
        }

        calculate_offsets(&mut roots[i], root_base_offset, 0, &mut name_info);

        if sequential_roots {
            if roots[i].redefines.is_none() {
                running_section_offset += roots[i].byte_length;
            } else {
                let overlay_end = root_base_offset + roots[i].byte_length;
                if overlay_end > running_section_offset {
                    running_section_offset = overlay_end;
                }
            }
        }
    }

    for i in 0..roots.len() {
        let (left, right) = roots.split_at_mut(i);
        let (curr, tail) = right.split_first_mut().unwrap();
        resolve_renames_in_subtree(curr, left, tail, &name_info);
    }

    running_section_offset
}

fn find_preceding_sibling_offset(preceding: &[DataFieldIr], target_name: &str) -> Option<i64> {
    preceding
        .iter()
        .find(|sib| sib.name.eq_ignore_ascii_case(target_name))
        .map(|sib| sib.byte_offset)
}

fn resolve_from_name_info(
    field: &DataFieldIr,
    target_name: &str,
    name_info: &HashMap<String, FieldLayoutInfo>,
) -> Option<FieldLayoutInfo> {
    let q_target = if let Some(dot) = field.qualified_name.rfind('.') {
        format!("{}.{target_name}", &field.qualified_name[..dot])
    } else {
        target_name.to_owned()
    };
    name_info
        .get(&q_target.to_ascii_uppercase())
        .or_else(|| name_info.get(&target_name.to_ascii_uppercase()))
        .cloned()
}

#[allow(clippy::too_many_arguments)]
fn build_paths_and_lengths(
    field: &mut DataFieldIr,
    section_prefix: &str,
    parent_path: Option<&str>,
    ancestors: &mut Vec<String>,
    primary_source_file: &str,
    allocated_ids: &mut HashSet<String>,
    symbol_table: &mut super::symbols::SymbolTable,
    name_to_id: &mut HashMap<String, String>,
) {
    let path = match parent_path {
        Some(p) => format!("{p}.{}", field.name),
        None => field.name.clone(),
    };
    field.qualified_name = path.clone();

    let line = field.location.start_line;
    let clean_name = sanitize_id_part(&field.name);
    let base_id = format!("{section_prefix}_L{line}_{clean_name}");
    let id = if allocated_ids.contains(&base_id) {
        let mut occurrence = 2;
        while allocated_ids.contains(&format!("{base_id}_{occurrence}")) {
            occurrence += 1;
        }
        format!("{base_id}_{occurrence}")
    } else {
        base_id
    };
    allocated_ids.insert(id.clone());
    field.id = id.clone();

    if let Some(src_file) = &field.location.source_file {
        let loc_name = std::path::Path::new(src_file)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(src_file);
        let primary_name = std::path::Path::new(primary_source_file)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(primary_source_file);
        if primary_name.is_empty() || !loc_name.eq_ignore_ascii_case(primary_name) {
            let copy_stem = std::path::Path::new(loc_name)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or(loc_name)
                .to_ascii_uppercase();
            field.copybook_field_id = Some(format!("{copy_stem}:L{line}"));
        }
    }

    if !field.is_filler {
        name_to_id
            .entry(field.name.to_ascii_uppercase())
            .or_insert_with(|| id.clone());
        name_to_id.insert(path.to_ascii_uppercase(), id.clone());
        symbol_table.insert_field(id.clone(), &field.name, ancestors, &path);
    }
    for idx_name in &field.indexed_by {
        symbol_table.insert_index(
            id.clone(),
            idx_name,
            ancestors,
            &format!("{path}.{idx_name}"),
        );
    }

    ancestors.push(field.name.clone());
    for c88 in &mut field.conditions88 {
        c88.parent_field_id = id.clone();
        let clean_c88 = sanitize_id_part(c88.name.as_deref().unwrap_or("COND"));
        c88.id = format!("{id}_88_{clean_c88}");
        if let Some(cname) = &c88.name {
            let trimmed = cname.trim();
            if !trimmed.is_empty() {
                name_to_id
                    .entry(trimmed.to_ascii_uppercase())
                    .or_insert_with(|| id.clone());
                let c88_path = format!("{path}.{trimmed}");
                name_to_id.insert(c88_path.to_ascii_uppercase(), id.clone());
                symbol_table.insert_cond88(
                    id.clone(),
                    trimmed,
                    c88.values.clone(),
                    ancestors,
                    &c88_path,
                );
            }
        }
    }

    if is_renames(field) {
        ancestors.pop();
        field.element_byte_length = 0;
        field.byte_length = 0;
        field.logical_type = "Renames Alias".to_owned();
        return;
    }

    populate_pic_geometry(field);
    let multiplier = field
        .occurs_max
        .filter(|&m| m > 0)
        .map_or(1i64, i64::from);

    if field.children.is_empty() {
        let elem_bytes = calculate_elementary_byte_length(field.pic.as_deref(), &field.usage);
        field.element_byte_length = elem_bytes;
        field.byte_length = elem_bytes * multiplier;
        field.logical_type = infer_logical_type(field);
    } else {
        let mut total_group_bytes = 0i64;
        for child in &mut field.children {
            build_paths_and_lengths(
                child,
                section_prefix,
                Some(&path),
                ancestors,
                primary_source_file,
                allocated_ids,
                symbol_table,
                name_to_id,
            );
            if child.redefines.is_none() && !is_renames(child) {
                total_group_bytes += child.byte_length;
            }
        }
        field.element_byte_length = total_group_bytes;
        field.byte_length = total_group_bytes * multiplier;
        field.logical_type = infer_logical_type(field);
    }
    ancestors.pop();
}

fn calculate_offsets(
    field: &mut DataFieldIr,
    absolute_offset: i64,
    relative_offset: i64,
    name_info: &mut HashMap<String, FieldLayoutInfo>,
) {
    field.byte_offset = absolute_offset;
    field.relative_offset = relative_offset;
    let info = FieldLayoutInfo {
        id: field.id.clone(),
        byte_offset: field.byte_offset,
        relative_offset: field.relative_offset,
        byte_length: field.byte_length,
    };
    name_info
        .entry(field.name.to_ascii_uppercase())
        .or_insert_with(|| info.clone());
    name_info.insert(field.qualified_name.to_ascii_uppercase(), info);

    let mut child_running_rel: i64 = 0;
    for i in 0..field.children.len() {
        if is_renames(&field.children[i]) {
            continue;
        }
        if let Some(target_name) = field.children[i].redefines.clone() {
            if let Some((target_abs, target_rel)) = field.children[..i]
                .iter()
                .find(|sib| sib.name.eq_ignore_ascii_case(&target_name))
                .map(|sib| (sib.byte_offset, sib.relative_offset))
                .or_else(|| {
                    resolve_from_name_info(&field.children[i], &target_name, name_info)
                        .map(|v| (v.byte_offset, v.relative_offset))
                })
            {
                calculate_offsets(&mut field.children[i], target_abs, target_rel, name_info);
                continue;
            }
        }
        let child_abs = absolute_offset + child_running_rel;
        let child_rel = child_running_rel;
        calculate_offsets(&mut field.children[i], child_abs, child_rel, name_info);
        child_running_rel += field.children[i].byte_length;
    }
}

fn resolve_renames_in_subtree(
    field: &mut DataFieldIr,
    left_siblings: &[DataFieldIr],
    right_siblings: &[DataFieldIr],
    name_info: &HashMap<String, FieldLayoutInfo>,
) {
    if is_renames(field) {
        let from_target = field.renames_from.as_deref().and_then(|name| {
            find_in_siblings(left_siblings, right_siblings, name)
                .or_else(|| name_info.get(&name.to_ascii_uppercase()).cloned())
        });
        let thru_target = field.renames_thru.as_deref().and_then(|name| {
            find_in_siblings(left_siblings, right_siblings, name)
                .or_else(|| name_info.get(&name.to_ascii_uppercase()).cloned())
        });
        if let Some(from) = from_target {
            field.renames_from_field_id = Some(from.id);
            field.byte_offset = from.byte_offset;
            field.relative_offset = from.relative_offset;
            if let Some(thru) = thru_target {
                field.renames_thru_field_id = Some(thru.id);
                let span_end = thru.byte_offset + thru.byte_length;
                field.byte_length = if span_end >= from.byte_offset {
                    span_end - from.byte_offset
                } else {
                    from.byte_length
                };
            } else {
                field.byte_length = from.byte_length;
            }
            field.element_byte_length = field.byte_length;
            field.logical_type = format!("Renames Alias ({} bytes)", field.byte_length);
        }
    }
    for i in 0..field.children.len() {
        let (left, right) = field.children.split_at_mut(i);
        let (curr, tail) = right.split_first_mut().unwrap();
        resolve_renames_in_subtree(curr, left, tail, name_info);
    }
}

fn find_in_siblings(
    left: &[DataFieldIr],
    right: &[DataFieldIr],
    target: &str,
) -> Option<FieldLayoutInfo> {
    for slice in [left, right] {
        for sib in slice {
            if sib.name.eq_ignore_ascii_case(target) {
                return Some(FieldLayoutInfo {
                    id: sib.id.clone(),
                    byte_offset: sib.byte_offset,
                    relative_offset: sib.relative_offset,
                    byte_length: sib.byte_length,
                });
            }
            if let Some(found) = find_descendant(sib, target) {
                return Some(found);
            }
        }
    }
    None
}

fn find_descendant(root: &DataFieldIr, target: &str) -> Option<FieldLayoutInfo> {
    for child in &root.children {
        if child.name.eq_ignore_ascii_case(target) {
            return Some(FieldLayoutInfo {
                id: child.id.clone(),
                byte_offset: child.byte_offset,
                relative_offset: child.relative_offset,
                byte_length: child.byte_length,
            });
        }
        if let Some(found) = find_descendant(child, target) {
            return Some(found);
        }
    }
    None
}

fn is_renames(field: &DataFieldIr) -> bool {
    field.level == 66 || field.renames_from.is_some()
}

fn populate_pic_geometry(field: &mut DataFieldIr) {
    let Some(raw_pic) = field.pic.as_deref() else {
        return;
    };
    let pic = raw_pic.trim().to_ascii_uppercase();
    if pic.is_empty() || pic.contains('X') || pic.contains('A') {
        return;
    }
    let (int_digits, dec_digits) = if let Some((l, r)) = pic.split_once('V') {
        (
            count_digits(&expand_pic_repetitions(l)),
            count_digits(&expand_pic_repetitions(r)),
        )
    } else if let Some((l, r)) = pic.split_once('.') {
        (
            count_digits(&expand_pic_repetitions(l)),
            count_digits(&expand_pic_repetitions(r)),
        )
    } else {
        (count_digits(&expand_pic_repetitions(&pic)), 0)
    };
    if int_digits + dec_digits > 0 {
        field.integer_digits = Some(int_digits);
        field.scale_digits = Some(dec_digits);
        field.is_signed = pic.contains('S')
            || pic.contains('+')
            || pic.contains('-')
            || pic.contains("CR")
            || pic.contains("DB");
    }
}

fn infer_logical_type(field: &DataFieldIr) -> String {
    if !field.children.is_empty() {
        if let Some(max) = field.occurs_max.filter(|&m| m > 1) {
            return format!("Group Array [{max}]");
        }
        return "Group".to_owned();
    }

    let pic = field
        .pic
        .as_deref()
        .unwrap_or("")
        .trim()
        .to_ascii_uppercase();
    let usage = field.usage.to_ascii_uppercase().replace('-', "_");

    if pic.is_empty() {
        return match usage.as_str() {
            "POINTER" | "PROCEDURE_POINTER" => "Memory Pointer (4 bytes)".to_owned(),
            "INDEX" => "Table Index (4 bytes)".to_owned(),
            "COMP_1" => "Float (Single Precision, 4 bytes)".to_owned(),
            "COMP_2" => "Double (Double Precision, 8 bytes)".to_owned(),
            _ => "Elementary".to_owned(),
        };
    }

    let is_signed = pic.contains('S');
    let has_decimal = pic.contains('V') || pic.contains('.');
    let (total_digits, dec_digits) = if has_decimal {
        let (l, r) = pic
            .split_once('V')
            .or_else(|| pic.split_once('.'))
            .unwrap();
        let int_d = count_digits(&expand_pic_repetitions(l));
        let dec_d = count_digits(&expand_pic_repetitions(r));
        (int_d + dec_d, dec_d)
    } else {
        (count_digits(&expand_pic_repetitions(&pic)), 0)
    };

    if pic.contains('X') || pic.contains('A') {
        let len = expand_pic_repetitions(&pic).len();
        return format!("Alphanumeric ({len} chars)");
    }

    if usage == "COMP_3" || usage == "PACKED_DECIMAL" {
        let sign_str = if is_signed { "Signed " } else { "" };
        return if has_decimal {
            format!("{sign_str}Decimal({total_digits}, {dec_digits}) Packed")
        } else {
            format!("{sign_str}Integer({total_digits}) Packed")
        };
    }

    if matches!(
        usage.as_str(),
        "COMP" | "COMP_4" | "COMP_5" | "BINARY"
    ) {
        let sign_str = if is_signed { "Signed " } else { "Unsigned " };
        return if total_digits <= 4 {
            format!("{sign_str}SmallInt (16-bit Binary)")
        } else if total_digits <= 9 {
            format!("{sign_str}Integer (32-bit Binary)")
        } else {
            format!("{sign_str}BigInt (64-bit Binary)")
        };
    }

    if usage == "COMP_1" {
        return "Float (Single Precision, 4 bytes)".to_owned();
    }
    if usage == "COMP_2" {
        return "Double (Double Precision, 8 bytes)".to_owned();
    }

    let sign_str = if is_signed { "Signed " } else { "" };
    if has_decimal {
        format!("{sign_str}Decimal Display ({total_digits}, {dec_digits})")
    } else {
        format!("{sign_str}Numeric Display ({total_digits} digits)")
    }
}

fn calculate_elementary_byte_length(pic: Option<&str>, usage: &str) -> i64 {
    let u = usage.to_ascii_uppercase().replace('-', "_");
    let Some(raw_pic) = pic.map(str::trim).filter(|s| !s.is_empty()) else {
        return match u.as_str() {
            "POINTER" | "INDEX" | "PROCEDURE_POINTER" => 4,
            "COMP_1" => 4,
            "COMP_2" => 8,
            _ => 0,
        };
    };
    let normalized = expand_pic_repetitions(&raw_pic.to_ascii_uppercase());
    let total_digits = count_digits(&normalized) as i64;
    let display_chars = count_display_characters(&normalized) as i64;

    match u.as_str() {
        "COMP" | "COMP_4" | "COMP_5" | "BINARY" => {
            if total_digits <= 4 {
                2
            } else if total_digits <= 9 {
                4
            } else {
                8
            }
        }
        "COMP_3" | "PACKED_DECIMAL" => (total_digits / 2) + 1,
        "COMP_1" => 4,
        "COMP_2" => 8,
        "POINTER" | "INDEX" | "PROCEDURE_POINTER" => 4,
        _ => {
            if display_chars > 0 {
                display_chars
            } else if total_digits > 0 {
                total_digits
            } else {
                1
            }
        }
    }
}

fn expand_pic_repetitions(pic: &str) -> String {
    let mut sb = String::with_capacity(pic.len());
    let bytes = pic.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'(' {
            if let Some(rel_close) = pic[i..].find(')') {
                let close = i + rel_close;
                if let Some(prev_char) = sb.chars().last() {
                    if let Ok(count) = pic[i + 1..close].trim().parse::<usize>() {
                        for _ in 1..count {
                            sb.push(prev_char);
                        }
                    }
                    i = close + 1;
                    continue;
                }
            }
        }
        let ch = pic[i..].chars().next().unwrap();
        sb.push(ch);
        i += ch.len_utf8();
    }
    sb
}

fn count_digits(normalized_pic: &str) -> u32 {
    normalized_pic
        .chars()
        .filter(|c| matches!(c, '9' | 'Z' | '*' | '+' | '-' | '$'))
        .count() as u32
}

fn count_display_characters(normalized_pic: &str) -> u32 {
    let chars: Vec<char> = normalized_pic.chars().collect();
    let mut count = 0u32;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == 'V' || c == 'S' {
            i += 1;
            continue;
        }
        if (c == 'C' && chars.get(i + 1) == Some(&'R'))
            || (c == 'D' && chars.get(i + 1) == Some(&'B'))
        {
            count += 2;
            i += 2;
            continue;
        }
        count += 1;
        i += 1;
    }
    count
}

impl DataFieldIr {
    pub fn to_json(&self) -> Value {
        let mut map = Map::new();
        map.insert("id".into(), json!(self.id));
        map.insert("qualifiedName".into(), json!(self.qualified_name));
        if let Some(cb) = &self.copybook_field_id {
            map.insert("copybookFieldId".into(), json!(cb));
        }
        map.insert("level".into(), json!(self.level));
        map.insert("name".into(), json!(self.name));
        if let Some(pic) = &self.pic {
            map.insert("pic".into(), json!(pic));
        }
        if let Some(int_d) = self.integer_digits {
            map.insert("integerDigits".into(), json!(int_d));
        }
        if let Some(scale_d) = self.scale_digits {
            map.insert("scaleDigits".into(), json!(scale_d));
        }
        if self.is_signed {
            map.insert("isSigned".into(), json!(true));
        }
        map.insert("usage".into(), json!(self.usage));
        if let Some(val) = &self.value {
            map.insert("value".into(), json!(val));
        }
        if let Some(red) = &self.redefines {
            map.insert("redefines".into(), json!(red));
        }
        if let Some(rf) = &self.renames_from {
            map.insert("renamesFrom".into(), json!(rf));
        }
        if let Some(rfid) = &self.renames_from_field_id {
            map.insert("renamesFromFieldId".into(), json!(rfid));
        }
        if let Some(rt) = &self.renames_thru {
            map.insert("renamesThru".into(), json!(rt));
        }
        if let Some(rtid) = &self.renames_thru_field_id {
            map.insert("renamesThruFieldId".into(), json!(rtid));
        }
        map.insert("logicalType".into(), json!(self.logical_type));
        map.insert("byteOffset".into(), json!(self.byte_offset));
        map.insert("relativeOffset".into(), json!(self.relative_offset));
        map.insert("byteLength".into(), json!(self.byte_length));
        map.insert("elementByteLength".into(), json!(self.element_byte_length));
        if let Some(min) = self.occurs_min {
            map.insert("occursMin".into(), json!(min));
        }
        if let Some(max) = self.occurs_max {
            map.insert("occursMax".into(), json!(max));
        }
        if let Some(dep) = &self.depending_on {
            map.insert("dependingOn".into(), json!(dep));
        }
        if !self.indexed_by.is_empty() {
            map.insert("indexedBy".into(), json!(self.indexed_by));
        }
        if self.is_filler {
            map.insert("isFiller".into(), json!(true));
        }
        if self.is_justified {
            map.insert("isJustified".into(), json!(true));
        }
        if self.is_blank_when_zero {
            map.insert("isBlankWhenZero".into(), json!(true));
        }
        if self.is_synchronized {
            map.insert("isSynchronized".into(), json!(true));
        }
        if self.is_sign_separate {
            map.insert("isSignSeparate".into(), json!(true));
        }
        if !self.conditions88.is_empty() {
            map.insert(
                "conditions88".into(),
                Value::Array(self.conditions88.iter().map(Condition88Ir::to_json).collect()),
            );
        }
        if !self.children.is_empty() {
            map.insert(
                "children".into(),
                Value::Array(self.children.iter().map(DataFieldIr::to_json).collect()),
            );
        }
        map.insert("location".into(), self.location.to_json());
        Value::Object(map)
    }
}

impl Condition88Ir {
    pub fn to_json(&self) -> Value {
        let mut map = Map::new();
        map.insert("id".into(), json!(self.id));
        map.insert("parentFieldId".into(), json!(self.parent_field_id));
        if let Some(name) = &self.name {
            map.insert("name".into(), json!(name));
        }
        if !self.values.is_empty() {
            map.insert("values".into(), json!(self.values));
        }
        if !self.value_intervals.is_empty() {
            let ivs: Vec<Value> = self
                .value_intervals
                .iter()
                .map(|(from, thru)| {
                    let mut m = Map::new();
                    m.insert("from".into(), json!(from));
                    if let Some(t) = thru {
                        m.insert("thru".into(), json!(t));
                    }
                    Value::Object(m)
                })
                .collect();
            map.insert("valueIntervals".into(), Value::Array(ivs));
        }
        map.insert("location".into(), self.location.to_json());
        Value::Object(map)
    }
}
