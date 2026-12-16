impl SourceMap {
    /// Translate all caller extents and their optional unique chains.
    pub fn component_locations(&self) -> Result<ComponentLocations, String> {
        let mut bytes = LocLoans::default();
        let mut sources = vec![];
        let mut paths = vec![];
        for (i, text) in self.sources.texts.iter().enumerate() {
            let home = self.sources.home(i).unwrap_or_default();
            paths.push(home.into());
            sources.extend(bytes.put(home.as_bytes()));
            sources.extend(bytes.put(text.as_bytes()));
        }
        let mut inst = vec![];
        for item in &self.sites.instances {
            inst.push(item.parent.unwrap_or(u32::MAX));
            if let Some(span) = item.span {
                inst.extend(loc_span(span));
                let e = self.sites.extents.get(&span).copied().unwrap_or(span);
                inst.extend([e.line, e.end_col]);
            } else {
                inst.extend([u32::MAX, 0, 0, 0, 0, 0]);
            }
        }
        let mut uses = vec![];
        for &(s, e) in &self.sites.component_uses {
            uses.extend(loc_span(s));
            uses.extend([e.line, e.end_col]);
        }
        let mut calls = vec![0; 5 * self.sites.component_uses.len()];
        let mut chains = vec![0; crate::map::loc_capacity(3 * self.sites.component_uses.len())];
        loop {
            let n = cli_k::cli_loc_call_records(
                &bytes.bytes,
                &sources,
                &inst,
                &uses,
                &mut calls,
                &mut chains,
            )
            .unwrap();
            if n == -1 {
                chains.resize(crate::map::loc_grow(chains.len()), 0);
                continue;
            }
            if n < 0 {
                return Err(loc_error(n));
            }
            chains.truncate(n as usize * 3);
            break;
        }
        let ranges = calls
            .chunks_exact(5)
            .map(|r| {
                let call = (r[0], [r[1], r[2]]);
                let enclosing = (r[4] != u32::MAX).then(|| {
                    chains[r[3] as usize * 3..][..r[4] as usize * 3]
                        .chunks_exact(3)
                        .map(|s| (s[0], [s[1], s[2]]))
                        .collect()
                });
                UseLocation { call, enclosing }
            })
            .collect();
        Ok(ComponentLocations { paths, ranges })
    }
}
