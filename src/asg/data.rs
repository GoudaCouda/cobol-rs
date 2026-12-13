use super::{clean_context_text, SourceLocation};
use crate::{
    grammar::cobolparser::{
        CommunicationSectionContextAttrs, CompilationUnitContextAttrs,
        DataBaseSectionContextAttrs, DataDescriptionEntryContext,
        DataDescriptionEntryContextAttrs, DataDescriptionEntryExecSqlContext,
        DataDescriptionEntryFormat1Context, DataDescriptionEntryFormat1ContextAttrs,
        DataDescriptionEntryFormat2Context, DataDescriptionEntryFormat2ContextAttrs,
        DataDescriptionEntryFormat3Context, DataDescriptionEntryFormat3ContextAttrs,
        DataDivisionContext, DataDivisionContextAttrs, DataDivisionSectionContextAttrs,
        DataOccursClauseContext, DataOccursClauseContextAttrs, DataOccursDependingContextAttrs,
        DataOccursIndexedContextAttrs, DataOccursToContextAttrs, DataPictureClauseContext,
        DataPictureClauseContextAttrs, DataRedefinesClauseContext, DataRedefinesClauseContextAttrs,
        DataRenamesClauseContextAttrs, DataSignClauseContext, DataSignClauseContextAttrs,
        DataUsageClauseContext, DataUsageClauseContextAttrs, DataValueClauseContextAttrs,
        DataValueIntervalContextAttrs, DataValueIntervalToContextAttrs,
        FileDescriptionEntryContextAttrs, FileSectionContextAttrs,
        LinkageSectionContextAttrs, LocalStorageSectionContextAttrs, ProgramUnitContextAttrs,
        QualifiedDataNameContextAttrs, QualifiedDataNameFormat1ContextAttrs,
        ReportDescriptionContextAttrs, ReportSectionContextAttrs, ScreenDescriptionEntryContextAttrs,
        ScreenSectionContextAttrs, StartRuleContext, StartRuleContextAttrs,
        WorkingStorageSectionContextAttrs,
    },
    preprocessor::SourceMap,
};
use antlr4rust::tree::ParseTree;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DataEntryId(pub usize);

#[derive(Clone, Debug, Default)]
pub struct DataDivisionAsg {
    pub entries: Vec<DataEntry>,
    pub working_storage_roots: Vec<DataEntryId>,
    pub linkage_roots: Vec<DataEntryId>,
    pub local_storage_roots: Vec<DataEntryId>,
    pub communication_roots: Vec<DataEntryId>,
    pub communication_descriptions: Vec<SectionEntryAsg>,
    pub report_descriptions: Vec<ReportDescriptionAsg>,
    pub screen_entries: Vec<ScreenDescriptionAsg>,
    pub database_entries: Vec<SectionEntryAsg>,
    pub file_descriptions: Vec<FileDescriptionAsg>,
}

#[derive(Clone, Debug)]
pub struct SectionEntryAsg {
    pub raw_text: String,
    pub location: SourceLocation,
}

#[derive(Clone, Debug)]
pub struct ReportDescriptionAsg {
    pub header_text: Option<String>,
    pub location: SourceLocation,
    pub groups: Vec<SectionEntryAsg>,
}

#[derive(Clone, Debug)]
pub struct ScreenDescriptionAsg {
    pub level: Option<u8>,
    pub raw_text: String,
    pub location: SourceLocation,
}

#[derive(Clone, Debug)]
pub struct FileDescriptionAsg {
    pub name: String,
    pub location: SourceLocation,
    pub roots: Vec<DataEntryId>,
}

#[derive(Clone, Debug)]
pub struct DataEntry {
    pub id: DataEntryId,
    pub level: Option<u8>,
    pub name: Option<String>,
    pub location: SourceLocation,
    pub parent: Option<DataEntryId>,
    pub predecessor: Option<DataEntryId>,
    pub successor: Option<DataEntryId>,
    pub kind: DataEntryKind,
}

#[derive(Clone, Debug)]
pub enum DataEntryKind {
    Group(GroupData),
    Rename(RenameData),
    Condition88(Condition88Data),
    ExecSql(ExecSqlData),
}

#[derive(Clone, Debug, Default)]
pub struct GroupData {
    pub is_filler: bool,
    pub pic: Option<String>,
    pub usage: Option<String>,
    pub value: Option<String>,
    pub redefines: Option<String>,
    pub is_sign_separate: bool,
    pub is_justified: bool,
    pub is_blank_when_zero: bool,
    pub is_synchronized: bool,
    pub occurs: Option<OccursData>,
    pub children: Vec<DataEntryId>,
}

#[derive(Clone, Debug, Default)]
pub struct OccursData {
    pub min: Option<u32>,
    pub max: Option<u32>,
    pub depending_on: Option<String>,
    pub indexed_by: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct RenameData {
    pub from: Option<String>,
    pub thru: Option<String>,
}

#[derive(Clone, Debug)]
pub struct ValueIntervalData {
    pub raw: String,
    pub from: String,
    pub thru: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Condition88Data {
    pub intervals: Vec<ValueIntervalData>,
}

#[derive(Clone, Debug)]
pub struct ExecSqlData {
    pub raw_sql: String,
}

impl DataDivisionAsg {
    pub fn build_from_start<'input>(
        start: &StartRuleContext<'input>,
        code: &str,
        source_map: &SourceMap,
    ) -> Self {
        let mut asg = Self::default();
        let Some(cu) = start.compilationUnit() else {
            return asg;
        };
        if let Some(pu) = cu.programUnit_all().into_iter().next() {
            if let Some(dd) = pu.dataDivision() {
                asg.visit_data_division(&dd, code, source_map);
            }
        }
        asg
    }

    fn visit_data_division<'input>(
        &mut self,
        dd: &DataDivisionContext<'input>,
        code: &str,
        source_map: &SourceMap,
    ) {
        for sec in dd.dataDivisionSection_all() {
            if let Some(fs) = sec.fileSection() {
                for fd_ctx in fs.fileDescriptionEntry_all() {
                    let name = fd_ctx
                        .fileName()
                        .map(|f| f.get_text())
                        .unwrap_or_default();
                    let location = SourceLocation::from_ctx(&*fd_ctx, source_map);
                    let entries = fd_ctx.dataDescriptionEntry_all();
                    let roots = self.populate_container(
                        entries.iter().map(|e| &**e),
                        code,
                        source_map,
                    );
                    self.file_descriptions.push(FileDescriptionAsg {
                        name,
                        location,
                        roots,
                    });
                }
            }
            if let Some(ws) = sec.workingStorageSection() {
                let entries = ws.dataDescriptionEntry_all();
                let mut roots =
                    self.populate_container(entries.iter().map(|e| &**e), code, source_map);
                self.working_storage_roots.append(&mut roots);
            }
            if let Some(ls) = sec.linkageSection() {
                let entries = ls.dataDescriptionEntry_all();
                let mut roots =
                    self.populate_container(entries.iter().map(|e| &**e), code, source_map);
                self.linkage_roots.append(&mut roots);
            }
            if let Some(lss) = sec.localStorageSection() {
                let entries = lss.dataDescriptionEntry_all();
                let mut roots =
                    self.populate_container(entries.iter().map(|e| &**e), code, source_map);
                self.local_storage_roots.append(&mut roots);
            }
            if let Some(comm) = sec.communicationSection() {
                for cd in comm.communicationDescriptionEntry_all() {
                    self.communication_descriptions.push(SectionEntryAsg {
                        raw_text: clean_context_text(&*cd, code),
                        location: SourceLocation::from_ctx(&*cd, source_map),
                    });
                }
                let entries = comm.dataDescriptionEntry_all();
                let mut roots =
                    self.populate_container(entries.iter().map(|e| &**e), code, source_map);
                self.communication_roots.append(&mut roots);
            }
            if let Some(rep) = sec.reportSection() {
                for rd in rep.reportDescription_all() {
                    let header_text = rd
                        .reportDescriptionEntry()
                        .map(|e| clean_context_text(&*e, code));
                    let groups = rd
                        .reportGroupDescriptionEntry_all()
                        .into_iter()
                        .map(|g| SectionEntryAsg {
                            raw_text: clean_context_text(&*g, code),
                            location: SourceLocation::from_ctx(&*g, source_map),
                        })
                        .collect();
                    self.report_descriptions.push(ReportDescriptionAsg {
                        header_text,
                        location: SourceLocation::from_ctx(&*rd, source_map),
                        groups,
                    });
                }
            }
            if let Some(scr) = sec.screenSection() {
                for se in scr.screenDescriptionEntry_all() {
                    let level = se
                        .INTEGERLITERAL()
                        .and_then(|t| t.get_text().trim().parse::<u8>().ok());
                    self.screen_entries.push(ScreenDescriptionAsg {
                        level,
                        raw_text: clean_context_text(&*se, code),
                        location: SourceLocation::from_ctx(&*se, source_map),
                    });
                }
            }
            if let Some(db) = sec.dataBaseSection() {
                for entry in db.dataBaseSectionEntry_all() {
                    self.database_entries.push(SectionEntryAsg {
                        raw_text: clean_context_text(&*entry, code),
                        location: SourceLocation::from_ctx(&*entry, source_map),
                    });
                }
            }
        }
    }

    fn populate_container<'a, 'input: 'a, I>(
        &mut self,
        contexts: I,
        code: &str,
        source_map: &SourceMap,
    ) -> Vec<DataEntryId>
    where
        I: IntoIterator<Item = &'a DataDescriptionEntryContext<'input>>,
    {
        let mut all_ids = Vec::new();
        let mut current_group: Option<DataEntryId> = None;

        for ctx in contexts {
            let Some(entry_id) = self.create_entry(ctx, code, source_map) else {
                continue;
            };
            if let Some(group_id) = current_group {
                self.group_entry(group_id, entry_id);
            }
            if matches!(self.entries[entry_id.0].kind, DataEntryKind::Group(_)) {
                current_group = Some(entry_id);
            }
            all_ids.push(entry_id);
        }

        let roots: Vec<DataEntryId> = all_ids
            .into_iter()
            .filter(|id| self.entries[id.0].parent.is_none())
            .collect();
        self.link_siblings(&roots);
        roots
    }

    fn link_siblings(&mut self, ids: &[DataEntryId]) {
        let mut prev: Option<DataEntryId> = None;
        for &id in ids {
            if let Some(p) = prev {
                self.entries[p.0].successor = Some(id);
                self.entries[id.0].predecessor = Some(p);
            }
            if let DataEntryKind::Group(ref group) = self.entries[id.0].kind {
                let children = group.children.clone();
                self.link_siblings(&children);
            }
            prev = Some(id);
        }
    }

    fn group_entry(&mut self, group_id: DataEntryId, entry_id: DataEntryId) {
        let Some(level) = self.entries[entry_id.0].level else {
            return;
        };
        if level == 77 || level == 66 {
            return;
        }
        let mut cursor = Some(group_id);
        while let Some(curr) = cursor {
            let curr_level = self.entries[curr.0].level.unwrap_or(0);
            if level > curr_level {
                if let DataEntryKind::Group(ref mut group) = self.entries[curr.0].kind {
                    group.children.push(entry_id);
                }
                self.entries[entry_id.0].parent = Some(curr);
                return;
            }
            cursor = self.entries[curr.0].parent;
        }
    }

    fn create_entry<'input>(
        &mut self,
        ctx: &DataDescriptionEntryContext<'input>,
        code: &str,
        source_map: &SourceMap,
    ) -> Option<DataEntryId> {
        if let Some(f1) = ctx.dataDescriptionEntryFormat1() {
            Some(self.add_format1(&f1, code, source_map))
        } else if let Some(f2) = ctx.dataDescriptionEntryFormat2() {
            Some(self.add_format2(&f2, source_map))
        } else if let Some(f3) = ctx.dataDescriptionEntryFormat3() {
            Some(self.add_format3(&f3, code, source_map))
        } else { ctx.dataDescriptionEntryExecSql().map(|sql| self.add_exec_sql(&sql, code, source_map)) }
    }

    fn alloc(&mut self, entry: DataEntry) -> DataEntryId {
        let id = entry.id;
        self.entries.push(entry);
        id
    }

    fn add_format1<'input>(
        &mut self,
        ctx: &DataDescriptionEntryFormat1Context<'input>,
        code: &str,
        source_map: &SourceMap,
    ) -> DataEntryId {
        let level = if ctx.LEVEL_NUMBER_77().is_some() {
            Some(77)
        } else {
            ctx.INTEGERLITERAL()
                .and_then(|lit| lit.get_text().parse::<u8>().ok())
        };
        let is_filler = ctx.FILLER().is_some();
        let name = ctx.dataName().map(|n| n.get_text());
        let location = SourceLocation::from_ctx(ctx, source_map);

        let mut group = GroupData {
            is_filler,
            ..Default::default()
        };
        if let Some(pic) = ctx.dataPictureClause_all().into_iter().next() {
            group.pic = extract_picture(&pic);
        }
        if let Some(usage) = ctx.dataUsageClause_all().into_iter().next() {
            group.usage = extract_usage(&usage);
        }
        if let Some(val) = ctx.dataValueClause_all().into_iter().next() {
            let raw = clean_context_text(&*val, code);
            group.value = Some(clean_value(&raw));
        }
        if let Some(red) = ctx.dataRedefinesClause_all().into_iter().next() {
            group.redefines = extract_redefines(&red, code);
        }
        if let Some(sign) = ctx.dataSignClause_all().into_iter().next() {
            group.is_sign_separate = extract_sign_separate(&sign);
        }
        if has_justified(&ctx.dataJustifiedClause_all()) {
            group.is_justified = true;
        }
        if has_blank_when_zero(&ctx.dataBlankWhenZeroClause_all()) {
            group.is_blank_when_zero = true;
        }
        if has_synchronized(&ctx.dataSynchronizedClause_all()) {
            group.is_synchronized = true;
        }
        if let Some(occurs) = ctx.dataOccursClause_all().into_iter().next() {
            group.occurs = Some(extract_occurs(&occurs, code));
        }

        let id = DataEntryId(self.entries.len());
        self.alloc(DataEntry {
            id,
            level,
            name,
            location,
            parent: None,
            predecessor: None,
            successor: None,
            kind: DataEntryKind::Group(group),
        })
    }

    fn add_format2<'input>(
        &mut self,
        ctx: &DataDescriptionEntryFormat2Context<'input>,
        source_map: &SourceMap,
    ) -> DataEntryId {
        let name = ctx.dataName().map(|n| n.get_text());
        let location = SourceLocation::from_ctx(ctx, source_map);
        let (from, thru) = if let Some(ren) = ctx.dataRenamesClause() {
            let mut qnames = ren.qualifiedDataName_all().into_iter();
            let from = qnames.next().map(|q| qualified_name_last(&q));
            let thru = qnames.next().map(|q| qualified_name_last(&q));
            (from, thru)
        } else {
            (None, None)
        };

        let id = DataEntryId(self.entries.len());
        self.alloc(DataEntry {
            id,
            level: Some(66),
            name,
            location,
            parent: None,
            predecessor: None,
            successor: None,
            kind: DataEntryKind::Rename(RenameData { from, thru }),
        })
    }

    fn add_format3<'input>(
        &mut self,
        ctx: &DataDescriptionEntryFormat3Context<'input>,
        code: &str,
        source_map: &SourceMap,
    ) -> DataEntryId {
        let name = ctx.conditionName().map(|n| n.get_text());
        let location = SourceLocation::from_ctx(ctx, source_map);
        let mut intervals = Vec::new();
        if let Some(val_clause) = ctx.dataValueClause() {
            let clause_intervals = val_clause.dataValueInterval_all();
            if clause_intervals.is_empty() {
                let raw = clean_value(&clean_context_text(&*val_clause, code));
                intervals.push(ValueIntervalData {
                    raw: raw.clone(),
                    from: raw,
                    thru: None,
                });
            } else {
                for iv in clause_intervals {
                    let raw = clean_value(&clean_context_text(&*iv, code));
                    let from = iv
                        .dataValueIntervalFrom()
                        .map(|f| clean_value(&clean_context_text(&*f, code)))
                        .unwrap_or_else(|| raw.clone());
                    let thru = iv.dataValueIntervalTo().map(|t| {
                        let text = t
                            .literal()
                            .map(|lit| clean_context_text(&*lit, code))
                            .unwrap_or_else(|| clean_context_text(&*t, code));
                        clean_value(&text)
                    });
                    intervals.push(ValueIntervalData { raw, from, thru });
                }
            }
        }

        let id = DataEntryId(self.entries.len());
        self.alloc(DataEntry {
            id,
            level: Some(88),
            name,
            location,
            parent: None,
            predecessor: None,
            successor: None,
            kind: DataEntryKind::Condition88(Condition88Data { intervals }),
        })
    }

    fn add_exec_sql<'input>(
        &mut self,
        ctx: &DataDescriptionEntryExecSqlContext<'input>,
        code: &str,
        source_map: &SourceMap,
    ) -> DataEntryId {
        let location = SourceLocation::from_ctx(ctx, source_map);
        let raw = clean_context_text(ctx, code)
            .replace("*>EXECSQL", "")
            .replace('}', "");
        let raw_sql = raw.split_whitespace().collect::<Vec<_>>().join(" ");
        let raw_sql = raw_sql
            .strip_suffix('.')
            .map(str::trim_end)
            .unwrap_or(&raw_sql)
            .to_owned();

        let id = DataEntryId(self.entries.len());
        self.alloc(DataEntry {
            id,
            level: None,
            name: None,
            location,
            parent: None,
            predecessor: None,
            successor: None,
            kind: DataEntryKind::ExecSql(ExecSqlData { raw_sql }),
        })
    }
}

fn has_justified<T>(items: &[T]) -> bool {
    !items.is_empty()
}

fn has_blank_when_zero<T>(items: &[T]) -> bool {
    !items.is_empty()
}

fn has_synchronized<T>(items: &[T]) -> bool {
    !items.is_empty()
}

fn extract_picture<'input>(ctx: &DataPictureClauseContext<'input>) -> Option<String> {
    ctx.pictureString().map(|p| p.get_text())
}

fn extract_usage<'input>(ctx: &DataUsageClauseContext<'input>) -> Option<String> {
    let name = if ctx.BINARY().is_some() {
        "BINARY"
    } else if ctx.BIT().is_some() {
        "BIT"
    } else if ctx.COMP().is_some() || ctx.COMPUTATIONAL().is_some() {
        "COMP"
    } else if ctx.COMP_1().is_some() || ctx.COMPUTATIONAL_1().is_some() {
        "COMP_1"
    } else if ctx.COMP_2().is_some() || ctx.COMPUTATIONAL_2().is_some() {
        "COMP_2"
    } else if ctx.COMP_3().is_some() || ctx.COMPUTATIONAL_3().is_some() {
        "COMP_3"
    } else if ctx.COMP_4().is_some() || ctx.COMPUTATIONAL_4().is_some() {
        "COMP_4"
    } else if ctx.COMP_5().is_some() || ctx.COMPUTATIONAL_5().is_some() {
        "COMP_5"
    } else if ctx.CONTROL_POINT().is_some() {
        "CONTROL_POINT"
    } else if ctx.DATE().is_some() {
        "DATE"
    } else if ctx.DISPLAY().is_some() {
        "DISPLAY"
    } else if ctx.DISPLAY_1().is_some() {
        "DISPLAY_1"
    } else if ctx.DOUBLE().is_some() {
        "DOUBLE"
    } else if ctx.EVENT().is_some() {
        "EVENT"
    } else if ctx.FUNCTION_POINTER().is_some() {
        "FUNCTION_POINTER"
    } else if ctx.INDEX().is_some() {
        "INDEX"
    } else if ctx.KANJI().is_some() {
        "KANJI"
    } else if ctx.LOCK().is_some() {
        "LOCK"
    } else if ctx.NATIONAL().is_some() {
        "NATIONAL"
    } else if ctx.PACKED_DECIMAL().is_some() {
        "PACKED_DECIMAL"
    } else if ctx.POINTER().is_some() {
        "POINTER"
    } else if ctx.PROCEDURE_POINTER().is_some() {
        "PROCEDURE_POINTER"
    } else if ctx.REAL().is_some() {
        "REAL"
    } else if ctx.SQL().is_some() {
        "SQL"
    } else if ctx.TASK().is_some() {
        "TASK"
    } else {
        return None;
    };
    Some(name.to_owned())
}

fn extract_redefines<'input>(ctx: &DataRedefinesClauseContext<'input>, code: &str) -> Option<String> {
    ctx.dataName()
        .map(|n| n.get_text())
        .or_else(|| {
            let raw = clean_context_text(ctx, code);
            let rest = raw
                .strip_prefix("REDEFINES")
                .or_else(|| raw.strip_prefix("redefines"))
                .unwrap_or(&raw)
                .trim();
            (!rest.is_empty()).then(|| rest.to_owned())
        })
}

fn extract_sign_separate<'input>(ctx: &DataSignClauseContext<'input>) -> bool {
    ctx.SEPARATE().is_some()
}

fn extract_occurs<'input>(ctx: &DataOccursClauseContext<'input>, code: &str) -> OccursData {
    let from_val = ctx
        .integerLiteral()
        .and_then(|lit| lit.get_text().trim().parse::<u32>().ok());
    let to_val = ctx
        .dataOccursTo()
        .and_then(|to| to.integerLiteral())
        .and_then(|lit| lit.get_text().trim().parse::<u32>().ok());

    let (min, max) = if let Some(to) = to_val {
        (from_val, Some(to))
    } else if let Some(from) = from_val {
        (Some(from), Some(from))
    } else {
        (None, None)
    };

    let depending_on = ctx.dataOccursDepending().map(|dep| {
        if let Some(q) = dep.qualifiedDataName() {
            clean_context_text(&*q, code)
        } else {
            let raw = clean_context_text(&*dep, code);
            let mut words = raw.split_whitespace();
            if words.next().is_some_and(|w| w.eq_ignore_ascii_case("DEPENDING")) {
                let rest: Vec<_> = words.collect();
                if rest.first().is_some_and(|w| w.eq_ignore_ascii_case("ON")) {
                    rest[1..].join(" ")
                } else {
                    rest.join(" ")
                }
            } else {
                raw
            }
        }
    });

    let mut indexed_by = Vec::new();
    for idx_ctx in ctx.dataOccursIndexed_all() {
        for idx in idx_ctx.indexName_all() {
            indexed_by.push(idx.get_text());
        }
    }

    OccursData {
        min,
        max,
        depending_on,
        indexed_by,
    }
}

fn qualified_name_last<'input>(
    ctx: &crate::grammar::cobolparser::QualifiedDataNameContext<'input>,
) -> String {
    if let Some(format1) = ctx.qualifiedDataNameFormat1() {
        if let Some(dn) = format1.dataName() {
            return dn.get_text();
        }
        if let Some(cn) = format1.conditionName() {
            return cn.get_text();
        }
    }
    ctx.get_text()
}

pub fn clean_value(raw: &str) -> String {
    let mut s = raw.trim();
    let upper = s.to_ascii_uppercase();
    if upper.starts_with("VALUES") {
        s = s[6..].trim_start();
    } else if upper.starts_with("VALUE") {
        s = s[5..].trim_start();
    }
    let upper = s.to_ascii_uppercase();
    if upper.starts_with("ARE") && (s.len() == 3 || s.as_bytes()[3].is_ascii_whitespace()) {
        s = s[3..].trim_start();
    } else if upper.starts_with("IS") && (s.len() == 2 || s.as_bytes()[2].is_ascii_whitespace()) {
        s = s[2..].trim_start();
    }
    s = s.trim();
    if s.len() >= 2
        && ((s.starts_with('\'') && s.ends_with('\''))
            || (s.starts_with('"') && s.ends_with('"')))
    {
        let inner = s[1..s.len() - 1].trim();
        return inner.replace("''", "'").replace("\"\"", "\"");
    }
    s.to_owned()
}

#[cfg(test)]
mod tests {
    use super::DataDivisionAsg;
    use crate::cobol_runner::parse_cobol;
    use crate::preprocessor::{preprocess_str, PreprocessParams};
    use crate::SourceFormat;

    #[test]
    fn lowers_communication_report_screen_and_database_sections() {
        let cobol = r#"       IDENTIFICATION DIVISION.
       PROGRAM-ID. DATASECS.
       DATA DIVISION.
       COMMUNICATION SECTION.
       CD IN-COMM FOR INPUT
          SYMBOLIC QUEUE IS WS-Q.
       01 WS-COMM-ITEM PIC X(10).
       REPORT SECTION.
       RD EMP-RPT
          PAGE LIMIT IS 60 LINES.
       01 DET-LINE TYPE IS DETAIL.
          05 COLUMN 1 PIC X(10) SOURCE WS-COMM-ITEM.
       SCREEN SECTION.
       01 MAIN-SCR.
          05 LINE 1 COLUMN 1 VALUE "HELLO".
       PROCEDURE DIVISION.
       MAIN-PARA.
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
        let (code, source_map) =
            preprocess_str(cobol, "DATASECS.cbl", &params, &mut active).expect("preprocess_str");
        let tree = parse_cobol(&code, false).expect("parse_cobol");
        let asg = DataDivisionAsg::build_from_start(&tree, &code, &source_map);

        assert_eq!(asg.communication_descriptions.len(), 1);
        assert_eq!(asg.communication_roots.len(), 1);
        assert_eq!(asg.report_descriptions.len(), 1);
        assert_eq!(asg.report_descriptions[0].groups.len(), 2);
        assert_eq!(asg.screen_entries.len(), 2);
        assert_eq!(asg.screen_entries[0].level, Some(1));
        assert_eq!(asg.screen_entries[1].level, Some(5));
    }
}
