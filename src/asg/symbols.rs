use std::collections::HashMap;

/// A single entry in the Data Division symbol table (data item, 88-level condition, or INDEXED BY).
#[derive(Clone, Debug)]
pub struct SymbolEntry {
    pub field_id: String,
    /// Ancestor names ordered from immediate parent up to the 01-level root.
    pub ancestor_names_upper: Vec<String>,
    pub is_cond88: bool,
    pub cond88_name: Option<String>,
    pub cond88_values: Vec<String>,
}

/// Result of resolving a potentially qualified COBOL identifier or 88-level condition name.
#[derive(Clone, Debug)]
pub struct ResolvedSymbol {
    pub field_id: String,
    /// Whether ProLeap's ASG `DataDescriptionEntry.getCalls()` records a direct call for this reference.
    pub is_asg_resolved: bool,
    pub cond88_name: Option<String>,
    pub cond88_values: Vec<String>,
}

/// Scoped, qualification-aware symbol table for Data Division entries, 88-level conditions, and index names.
#[derive(Clone, Debug, Default)]
pub struct SymbolTable {
    entries: Vec<SymbolEntry>,
    by_name: HashMap<String, Vec<usize>>,
}

impl SymbolTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert_field(
        &mut self,
        field_id: String,
        name: &str,
        ancestors: &[String],
        _full_path: &str,
    ) {
        let name_upper = name.trim().to_ascii_uppercase();
        if name_upper.is_empty() {
            return;
        }
        let ancestor_names_upper = ancestors
            .iter()
            .rev()
            .map(|a| a.to_ascii_uppercase())
            .collect();
        let idx = self.entries.len();
        self.entries.push(SymbolEntry {
            field_id,
            ancestor_names_upper,
            is_cond88: false,
            cond88_name: None,
            cond88_values: Vec::new(),
        });
        self.by_name.entry(name_upper).or_default().push(idx);
    }

    pub fn insert_cond88(
        &mut self,
        parent_field_id: String,
        cond_name: &str,
        values: Vec<String>,
        ancestors_including_parent: &[String],
        _full_path: &str,
    ) {
        let name_upper = cond_name.trim().to_ascii_uppercase();
        if name_upper.is_empty() {
            return;
        }
        let ancestor_names_upper = ancestors_including_parent
            .iter()
            .rev()
            .map(|a| a.to_ascii_uppercase())
            .collect();
        let idx = self.entries.len();
        self.entries.push(SymbolEntry {
            field_id: parent_field_id,
            ancestor_names_upper,
            is_cond88: true,
            cond88_name: Some(cond_name.trim().to_owned()),
            cond88_values: values,
        });
        self.by_name.entry(name_upper).or_default().push(idx);
    }

    pub fn insert_index(
        &mut self,
        field_id: String,
        index_name: &str,
        ancestors: &[String],
        full_path: &str,
    ) {
        self.insert_field(field_id, index_name, ancestors, full_path);
    }

    /// Resolve a COBOL reference chain `[target, qual1, qual2, ...]`.
    pub fn resolve(&self, chain: &[&str]) -> Option<ResolvedSymbol> {
        let head = chain.first()?.trim().to_ascii_uppercase();
        if head.is_empty() {
            return None;
        }
        let indices = self.by_name.get(&head)?;
        if chain.len() == 1 {
            let entry = &self.entries[indices[0]];
            return Some(ResolvedSymbol {
                field_id: entry.field_id.clone(),
                is_asg_resolved: !entry.is_cond88,
                cond88_name: entry.cond88_name.clone(),
                cond88_values: entry.cond88_values.clone(),
            });
        }

        let quals: Vec<String> = chain[1..]
            .iter()
            .map(|q| q.trim().to_ascii_uppercase())
            .collect();
        let mut matches: Vec<&SymbolEntry> = indices
            .iter()
            .map(|&idx| &self.entries[idx])
            .filter(|entry| matches_ancestor_subsequence(&entry.ancestor_names_upper, &quals))
            .collect();

        if matches.len() == 1 {
            let entry = matches.remove(0);
            let immediate_parent_match = quals.len() == 1
                && entry
                    .ancestor_names_upper
                    .first()
                    .is_some_and(|p| p == &quals[0]);
            return Some(ResolvedSymbol {
                field_id: entry.field_id.clone(),
                is_asg_resolved: !entry.is_cond88 && immediate_parent_match,
                cond88_name: entry.cond88_name.clone(),
                cond88_values: entry.cond88_values.clone(),
            });
        }

        // Fallback to first-wins without ASG call attribution when qualification is ambiguous/unresolved.
        let entry = &self.entries[indices[0]];
        Some(ResolvedSymbol {
            field_id: entry.field_id.clone(),
            is_asg_resolved: false,
            cond88_name: entry.cond88_name.clone(),
            cond88_values: entry.cond88_values.clone(),
        })
    }

    /// Resolve a qualified identifier only when there is exactly one matching declaration.
    pub fn unique_field_id(&self, chain: &[&str]) -> Option<&str> {
        let indices = self.by_name.get(&chain.first()?.to_ascii_uppercase())?;
        let qualifiers: Vec<_> = chain[1..].iter().map(|q| q.to_ascii_uppercase()).collect();
        let mut matches = indices.iter().map(|&i| &self.entries[i]).filter(|entry| {
            qualifiers.is_empty() || matches_ancestor_subsequence(&entry.ancestor_names_upper, &qualifiers)
        });
        let entry = matches.next()?;
        matches.next().is_none().then_some(entry.field_id.as_str())
    }

    pub fn resolve_expr(&self, expr: &str) -> Option<ResolvedSymbol> {
        let words: Vec<&str> = expr.split_whitespace().collect();
        if words.len() >= 3
            && words
                .iter()
                .skip(1)
                .step_by(2)
                .all(|w| w.eq_ignore_ascii_case("OF") || w.eq_ignore_ascii_case("IN"))
        {
            let chain: Vec<&str> = words.iter().step_by(2).copied().collect();
            return self.resolve(&chain);
        }
        self.resolve(&[expr.trim()])
    }

    pub fn contains_name(&self, name: &str) -> bool {
        self.by_name.contains_key(&name.trim().to_ascii_uppercase())
    }
}

fn matches_ancestor_subsequence(ancestors_nearest_first: &[String], quals: &[String]) -> bool {
    let mut pos = 0usize;
    for q in quals {
        let Some(found_rel) = ancestors_nearest_first[pos..].iter().position(|a| a == q) else {
            return false;
        };
        pos += found_rel + 1;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::SymbolTable;

    #[test]
    fn resolves_qualified_and_ambiguous_symbols() {
        let mut st = SymbolTable::new();
        st.insert_field(
            "WS_L1_A".into(),
            "CODE",
            &["LEFT-REC".into(), "SUB".into()],
            "LEFT-REC.SUB.CODE",
        );
        st.insert_field(
            "WS_L2_A".into(),
            "CODE",
            &["RIGHT-REC".into()],
            "RIGHT-REC.CODE",
        );

        let direct = st.resolve(&["CODE", "RIGHT-REC"]).unwrap();
        assert_eq!(direct.field_id, "WS_L2_A");
        assert!(direct.is_asg_resolved);

        let skipped = st.resolve(&["CODE", "LEFT-REC"]).unwrap();
        assert_eq!(skipped.field_id, "WS_L1_A");
        assert!(!skipped.is_asg_resolved);

        let full = st.resolve(&["CODE", "SUB", "LEFT-REC"]).unwrap();
        assert_eq!(full.field_id, "WS_L1_A");
        assert!(!full.is_asg_resolved);
    }

    #[test]
    fn resolves_scoped_cond88_names() {
        let mut st = SymbolTable::new();
        st.insert_cond88(
            "WS_L1_FLAG".into(),
            "IS-VALID",
            vec!["Y".into()],
            &["REC-1".into(), "FLAG".into()],
            "REC-1.FLAG.IS-VALID",
        );
        st.insert_cond88(
            "WS_L2_FLAG".into(),
            "IS-VALID",
            vec!["N".into()],
            &["REC-2".into(), "FLAG".into()],
            "REC-2.FLAG.IS-VALID",
        );

        let r2 = st.resolve(&["IS-VALID", "REC-2"]).unwrap();
        assert_eq!(r2.field_id, "WS_L2_FLAG");
        assert_eq!(r2.cond88_values, vec!["N"]);
        assert!(!r2.is_asg_resolved);
    }
}
