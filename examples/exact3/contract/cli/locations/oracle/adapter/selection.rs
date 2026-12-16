impl SourceMap {
    /// Compile a path with the caller's source capture mode.
    pub fn compile_path_capturing(
        path: &std::path::Path,
        capture: CaptureSites,
    ) -> Result<(exact_plan::Plan, Option<SourceMap>), crate::CompileError> {
        super::loc_compile(path, None, capture, false).map_err(|mut e| e.remove(0))
    }
    /// Compile the exact supplied source without rereading the file.
    pub fn compile_path_source_capturing(
        path: &std::path::Path,
        source: &str,
        capture: CaptureSites,
    ) -> Result<(exact_plan::Plan, Option<SourceMap>), crate::CompileError> {
        super::loc_compile(path, Some(source), capture, false).map_err(|mut e| e.remove(0))
    }

    /// Packed selection keys in lowering order.
    pub fn selection_keys(&self) -> impl Iterator<Item = u64> + '_ {
        let mut rows = vec![];
        for r in &self.sites.selections {
            rows.extend([
                r.key,
                r.candidates.len() as u64,
                r.winner.offset as u64,
                r.guards.len() as u64,
                r.inputs.len() as u64,
            ]);
        }
        let mut dst = vec![0; self.sites.selections.len()];
        let n = cli_k::cli_source_map_selection_keys(&rows, &mut dst).unwrap();
        dst.truncate(n.try_into().unwrap());
        dst.into_iter()
    }

    /// Development table with optional selection records.
    pub fn selection_table(&self, plan: &[u8], app: &std::path::Path) -> Result<Vec<u8>, String> {
        let table = self.development_table(plan, app)?;
        let data = self.selection_sites(plan)?;
        let mut dst = vec![0; table.len() + 4 + data.len()];
        let n = cli_k::cli_source_map_selection_table(&table, &data, &mut dst).unwrap();
        dst.truncate(n.try_into().unwrap());
        Ok(dst)
    }
}

fn loc_links(
    folded: &exact_forma::Folding,
    tuple: usize,
    side: usize,
    name: &str,
) -> Result<Vec<(u32, u32)>, String> {
    let mut data = vec![];
    let mut defs = vec![];
    let mut at = vec![];
    for checked in &folded.tokens {
        let decl = folded
            .design
            .tokens
            .iter()
            .find(|t| t.name.value == checked.name);
        let (pos, value) = if let Some(t) = decl {
            if let Some(i) = checked.by_tuple.selected[tuple][side] {
                let w = &t.whens[i];
                (Some((w.line, w.col)), w.value.value.as_str())
            } else {
                (Some((t.name.line, t.name.col)), t.value.value.as_str())
            }
        } else {
            (None, "")
        };
        at.push(pos);
        for s in [checked.name.as_str(), value] {
            defs.extend([data.len() as u32, s.len() as u32]);
            data.extend_from_slice(s.as_bytes());
        }
    }
    let mut ids = vec![0; at.len()];
    let n = cli_k::cli_token_links(&data, &defs, name.as_bytes(), &mut ids).unwrap();
    ids[..usize::try_from(n).unwrap()]
        .iter()
        .map(|id| at[*id as usize].ok_or_else(|| "selected token has no declaration".into()))
        .collect()
}
// All windows address one byte loan. All selection ranges use five
// words and are resolved against the observed sources inside K.
#[derive(Default)]
pub(super) struct SelectionLoan {
    pub(super) bytes: Vec<u8>,
    docs: Vec<u32>,
    pub(super) raw: Vec<u32>,
    pub(super) index: Vec<u64>,
}
impl SelectionLoan {
    pub(super) fn put(&mut self, data: &str) -> [u32; 2] {
        let pair = [
            self.bytes.len().try_into().unwrap(),
            data.len().try_into().unwrap(),
        ];
        self.bytes.extend_from_slice(data.as_bytes());
        pair
    }
    pub(super) fn name(&mut self, value: &str) {
        let at = self.put(value);
        self.raw.extend(at);
    }
    pub(super) fn span(&mut self, first: Span, end: Span) {
        self.raw.extend([
            first.source_id,
            first.line,
            first.col,
            end.line,
            end.end_col,
        ])
    }
    pub(super) fn decl(&mut self, source: usize, line: u32, col: u32) {
        self.raw.extend([source as u32, line, col, line, u32::MAX])
    }
    pub(super) fn finish(&mut self, tag: u64, key: u64, start: usize) {
        self.index
            .extend([tag, key, start as u64, self.raw.len() as u64])
    }
}

impl SourceMap {
    fn selection_sites(&self, bytes: &[u8]) -> Result<Vec<u8>, String> {
        let plan = exact_plan::Plan::decode(bytes).map_err(|e| e.to_string())?;
        let mut loan = SelectionLoan::default();
        let units = self.loc_units();
        for unit in units.rows() {
            for s in [
                self.sources
                    .homes
                    .get(unit[2] as usize)
                    .and_then(|s| s.as_deref())
                    .unwrap_or_default(),
                self.sources.texts[unit[4] as usize].as_ref(),
                self.sources.digests[unit[3] as usize].as_str(),
            ] {
                let pair = loan.put(s);
                loan.docs.extend(pair);
            }
        }
        self.token_selections(&plan, &mut loan)?;
        self.omitted_sites(&mut loan)?;
        let mut ends = self
            .loc_extents(
                self.sites
                    .selections
                    .iter()
                    .flat_map(|r| r.candidates.iter().copied())
                    .collect(),
            )
            .into_iter();
        for row in &self.sites.selections {
            let at = loan.raw.len();
            loan.raw.extend([
                row.candidates.len() as u32,
                row.guards.len() as u32,
                row.inputs.len() as u32,
                row.winner.offset,
                row.winner.len,
            ]);
            for &s in &row.candidates {
                loan.span(s, ends.next().unwrap())
            }
            for g in &row.guards {
                loan.raw.extend([g.offset, g.len])
            }
            for (name, (first, last), code) in &row.inputs {
                if let Some(n) = name {
                    loan.name(n)
                } else {
                    loan.raw.extend([u32::MAX, 0])
                }
                loan.raw.extend([code.offset, code.len]);
                loan.span(*first, *last);
            }
            loan.finish(0, row.key, at);
        }
        for arm in &self.sites.attribute_arms {
            let at = loan.raw.len();
            loan.raw.push(arm.condition[0].source_id);
            loan.name(&arm.attribute);
            loan.raw.extend([arm.winner.offset, arm.winner.len, 0]);
            for (i, [a, b]) in arm.leaves.into_iter().enumerate() {
                loan.raw[at + 5] |= ((a != b) as u32) << i;
                loan.raw
                    .extend([a.source_id, a.line, a.end_col, b.source_id, b.line, b.col]);
            }
            for [a, b] in [arm.leaves[0], arm.leaves[1], arm.condition] {
                loan.raw
                    .extend([a.source_id, a.line, a.col, b.source_id, b.line, b.end_col]);
            }
            loan.finish(3, arm.key, at);
        }
        let base = self
            .sites
            .selection_program
            .as_ref()
            .unwrap_or(&plan)
            .code
            .len();
        let program = self
            .sites
            .selection_program
            .as_ref()
            .map(|p| p.encode())
            .unwrap_or_default();
        let mut dst =
            vec![0; crate::map::loc_capacity(128 + program.len() * 4 + loan.raw.len() * 28)];
        loop {
            let mut work = vec![0; dst.len()];
            let rc = cli_k::cli_loc_selections(
                &loan.bytes,
                &loan.docs,
                &loan.raw,
                &loan.index,
                &program,
                &self.sites.arm_program,
                base as u32,
                &mut work,
                &mut dst,
            )
            .unwrap();
            if rc == -1 {
                dst.resize(crate::map::loc_grow(dst.len()), 0);
                continue;
            }
            if rc < 0 {
                return Err(super::loc_error(rc));
            }
            dst.truncate(rc as usize);
            return Ok(dst);
        }
    }

    fn token_selections(
        &self,
        plan: &exact_plan::Plan,
        loan: &mut SelectionLoan,
    ) -> Result<(), String> {
        for (source, _, text) in self.loc_designs(false) {
            let design = exact_forma::parse(text).map_err(|e| format!("{e:?}"))?;
            if !design.tokens.iter().any(|t| !t.whens.is_empty()) {
                continue;
            }
            let folded = exact_forma::traced(|| {
                exact_forma::check_design(design.clone(), &contract_lower::forma_vocab())
            })
            .map_err(|e| format!("{e:?}"))?;
            for (id, p) in plan.theme.iter().enumerate() {
                let name = plan.str(p.name);
                let Some(t) = folded.tokens.iter().find(|t| t.name == name) else {
                    continue;
                };
                let Some(token) = design.tokens.iter().find(|t| t.name.value == name) else {
                    continue;
                };
                let at = loan.raw.len();
                loan.raw
                    .extend([1 + token.whens.len() as u32, folded.tuples as u32, 0, 0, 0]);
                loan.decl(source, token.name.line, token.name.col);
                for w in &token.whens {
                    loan.decl(source, w.line, w.col)
                }
                for tuple in 0..folded.tuples {
                    for side in 0..2 {
                        let links = loc_links(&folded, tuple, side, name)?;
                        loan.raw.extend([
                            t.by_tuple.selected[tuple][side].map_or(0, |i| 1 + i as u32),
                            links.len() as u32,
                        ]);
                        for (line, col) in links {
                            loan.decl(source, line, col)
                        }
                    }
                }
                loan.finish(1, id as u64, at);
            }
        }
        Ok(())
    }
}
