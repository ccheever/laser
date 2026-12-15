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
        let mut data = vec![];
        let mut tokens = vec![];
        let mut dials = vec![];
        let mut aliases = vec![];
        let mut decls = vec![];
        let app = self
            .sources
            .app_design_source
            .map_or(u32::MAX, |i| i as u32);
        for (id, text) in self.sources.texts.iter().enumerate() {
            if id as u32 != app && !self.sources.home(id).is_some_and(|s| s.ends_with(".forma")) {
                continue;
            }
            let design = exact_forma::parse(text).map_err(|e| format!("{e:?}"))?;
            let mut pack = |dst: &mut Vec<u32>, name: &str, value: &str, flag: bool| {
                dst.push(id as u32);
                for s in [name, value] {
                    dst.extend([data.len() as u32, s.len() as u32]);
                    data.extend_from_slice(s.as_bytes());
                }
                dst.push(flag as u32);
            };
            for t in design.tokens {
                pack(
                    &mut tokens,
                    &t.name.value,
                    &t.value.value,
                    !t.whens.is_empty(),
                );
                aliases.push((id, t.name.line, t.name.col));
            }
            for d in design.dials {
                pack(
                    &mut dials,
                    &d.name.value,
                    &d.value.value,
                    d.kind.name() == "color",
                );
                decls.push(d.name);
            }
        }
        for (node, site) in self.sites.nodes.iter().enumerate() {
            let emitted = site.rows.iter().map(|r| r.0 as u32).collect::<Vec<_>>();
            for (row, applying, name) in &site.omitted {
                let mut result = [0; 2];
                let status = cli_k::cli_omitted_site(
                    *row as u32,
                    app,
                    name.as_bytes(),
                    &data,
                    &emitted,
                    &tokens,
                    &dials,
                    &mut result,
                )
                .unwrap();
                if status == 1 {
                    continue;
                }
                let at = loan.raw.len();
                loan.raw.push(status as u32);
                loan.name(name);
                if status == 0 {
                    let (id, l, c) = aliases[result[0] as usize];
                    let d = &decls[result[1] as usize];
                    loan.name(&d.value);
                    self.loc_extent(loan, *applying);
                    loan.decl(id, l, c);
                    loan.decl(id, d.line, d.col);
                }
                loan.finish(2, ((node as u64) << 32) | *row as u64, at);
            }
        }
        Ok(())
    }
}
