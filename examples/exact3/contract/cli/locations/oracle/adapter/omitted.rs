use super::{SourceMap, selection_sites::SelectionLoan};

impl SourceMap {
    #[doc(hidden)]
    pub fn omitted_style_record_count(&self) -> usize {
        let counts = self
            .sites
            .nodes
            .iter()
            .map(|s| s.omitted.len() as u32)
            .collect::<Vec<_>>();
        cli_k::cli_source_map_omitted_style_record_count(&counts).unwrap() as usize
    }

    pub(super) fn omitted_sites(&self, loan: &mut SelectionLoan) -> Result<(), String> {
        let mut tokens = vec![];
        let mut dials = vec![];
        let mut aliases = vec![];
        let mut decls = vec![];
        let app = self.loc_units().app().map_or(u32::MAX, |i| i as u32);
        for (id, home, text) in self.loc_designs(true) {
            let design = super::LocDesign::parse(home, text, id as u32 == app)?;
            let base = loan.bytes.len() as u32;
            if !design.fields.is_empty() {
                loan.bytes.extend_from_slice(&design.data)
            }
            for r in design.fields.chunks_exact(8) {
                let (defs, coords) = match r[6] {
                    4 => (&mut tokens, &mut aliases),
                    3 => (&mut dials, &mut decls),
                    _ => continue,
                };
                defs.extend([id as u32, base + r[0], r[1], base + r[2], r[3], r[7]]);
                coords.extend_from_slice(&r[4..6]);
            }
        }
        let starts = self
            .sites
            .nodes
            .iter()
            .flat_map(|node| node.omitted.iter().map(|(_, s, _)| *s))
            .collect();
        let mut ends = self.loc_extents(starts).into_iter();
        let mut emitted = vec![];
        let mut requests = vec![];
        for (node, site) in self.sites.nodes.iter().enumerate() {
            let start = emitted.len() as u32;
            emitted.extend(site.rows.iter().map(|r| r.0 as u32));
            for (row, s, name) in &site.omitted {
                let end = ends.next().unwrap();
                requests.extend([node as u32, *row as u32, start, site.rows.len() as u32]);
                requests.extend(loan.put(name));
                requests.extend([s.source_id, s.line, s.col, end.line, end.end_col]);
            }
        }
        let base = loan.raw.len();
        let i = loan.index.len();
        loan.raw.resize(base + 20 * (requests.len() / 11), 0);
        loan.index.resize(i + 4 * (requests.len() / 11), 0);
        let n = cli_k::cli_loc_omitted_rows(
            app,
            base as u32,
            &loan.bytes,
            &emitted,
            &requests,
            &tokens,
            &dials,
            &aliases,
            &decls,
            &mut loan.raw[base..],
            &mut loan.index[i..],
        )
        .unwrap();
        if n < 0 {
            return Err(super::loc_error(n));
        }
        loan.index.truncate(i + 4 * n as usize);
        loan.raw
            .truncate(loan.index.last().copied().unwrap_or_default() as usize);
        Ok(())
    }
}
