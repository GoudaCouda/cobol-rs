#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceMapEntry {
    pub prep_start_line: usize,
    pub prep_end_line: usize,
    pub source_file: String,
    pub orig_start_line: usize,
    pub orig_end_line: usize,
    /// Directive in the primary file that caused this expansion.
    pub include_line: Option<usize>,
}

impl SourceMapEntry {
    pub fn resolve_line(&self, prep_line: usize) -> usize {
        self.orig_start_line + (prep_line - self.prep_start_line)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedLocation {
    pub source_file: String,
    pub line: usize,
    pub column: usize,
    pub include_line: Option<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct SourceMap {
    pub primary_source_file: String,
    pub entries: Vec<SourceMapEntry>,
}

impl SourceMap {
    pub fn new(primary_source_file: impl Into<String>) -> Self {
        Self {
            primary_source_file: primary_source_file.into(),
            entries: Vec::new(),
        }
    }

    pub fn add_entry(
        &mut self,
        prep_start_line: usize,
        prep_end_line: usize,
        source_file: &str,
        orig_start_line: usize,
        orig_end_line: usize,
    ) {
        if prep_end_line >= prep_start_line {
            let file = if source_file.is_empty() {
                self.primary_source_file.clone()
            } else {
                source_file.to_owned()
            };
            self.entries.push(SourceMapEntry {
                prep_start_line,
                prep_end_line,
                source_file: file,
                orig_start_line,
                orig_end_line,
                include_line: None,
            });
        }
    }

    pub fn splice_child(&mut self, parent_prep_start_line: usize, child_map: &SourceMap) {
        if child_map.entries.is_empty() {
            return;
        }
        let offset = parent_prep_start_line.saturating_sub(1);
        for child in &child_map.entries {
            self.add_entry(
                child.prep_start_line + offset,
                child.prep_end_line + offset,
                &child.source_file,
                child.orig_start_line,
                child.orig_end_line,
            );
        }
    }

    pub fn add_code_segments(
        &mut self,
        prep_start: usize,
        prep_end: usize,
        code_start: usize,
        code_end: usize,
        source_file: &str,
        line_map: &[usize],
    ) {
        if prep_end < prep_start || code_end < code_start {
            return;
        }
        if line_map.is_empty() {
            self.add_entry(prep_start, prep_end, source_file, code_start, code_end);
            return;
        }

        let mut curr_prep_seg_start = prep_start;
        let mut curr_orig_seg_start = line_map
            .get(code_start)
            .copied()
            .filter(|&v| v > 0)
            .unwrap_or(code_start);
        let mut prev_orig_line = curr_orig_seg_start;

        for i in 1..=(prep_end - prep_start) {
            let c = code_start + i;
            let p = prep_start + i;
            let orig_line = line_map
                .get(c)
                .copied()
                .filter(|&v| v > 0)
                .unwrap_or(c);
            if orig_line != prev_orig_line + 1 {
                self.add_entry(
                    curr_prep_seg_start,
                    p - 1,
                    source_file,
                    curr_orig_seg_start,
                    prev_orig_line,
                );
                curr_prep_seg_start = p;
                curr_orig_seg_start = orig_line;
            }
            prev_orig_line = orig_line;
        }

        self.add_entry(
            curr_prep_seg_start,
            prep_end,
            source_file,
            curr_orig_seg_start,
            prev_orig_line,
        );
    }

    pub fn resolve(&self, prep_line: usize, prep_column: usize) -> ResolvedLocation {
        if self.entries.is_empty() {
            return ResolvedLocation {
                source_file: self.primary_source_file.clone(),
                include_line: None,
                line: prep_line,
                column: prep_column,
            };
        }

        let mut low = 0usize;
        let mut high = self.entries.len();
        while low < high {
            let mid = low + (high - low) / 2;
            let entry = &self.entries[mid];
            if prep_line < entry.prep_start_line {
                high = mid;
            } else if prep_line > entry.prep_end_line {
                low = mid + 1;
            } else {
                return ResolvedLocation {
                    source_file: entry.source_file.clone(),
                    include_line: entry.include_line,
                    line: entry.resolve_line(prep_line),
                    column: prep_column,
                };
            }
        }

        if low == 0 {
            let first = &self.entries[0];
            return ResolvedLocation {
                source_file: first.source_file.clone(),
                include_line: None,
                line: first.orig_start_line,
                column: prep_column,
            };
        }

        let last = self.entries.last().unwrap();
        let clamped_line = if prep_line >= last.prep_end_line {
            last.orig_end_line + (prep_line - last.prep_end_line)
        } else {
            last.orig_end_line.saturating_sub(last.prep_end_line - prep_line)
        };
        ResolvedLocation {
            source_file: last.source_file.clone(),
            include_line: None,
            line: clamped_line.max(1),
            column: prep_column,
        }
    }
}
