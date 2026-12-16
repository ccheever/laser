// Handles are local to this SourceMap. All payloads remain borrowed from
// its producers until the result has been converted to Rust references.
struct LocUnits(Vec<u32>);
impl LocUnits {
    fn app(&self) -> Option<usize> {
        (self.0[0] != u32::MAX).then_some(self.0[0] as usize)
    }
    fn rows(&self) -> impl Iterator<Item = &[u32]> {
        self.0[1..].chunks_exact(5)
    }
}
impl SourceMap {
    pub(crate) fn new(
        mut sites: Sites,
        sources: Sources,
        root: &Path,
        file: contract_syntax::File,
    ) -> Self {
        let counts = ["widgets", "live_activities", "watch"].map(|key| {
            sources
                .manifest
                .as_ref()
                .and_then(|m| m.json.get(key))
                .map_or(0, |v| {
                    v.as_array()
                        .map_or(u32::MAX, |a| a.len().try_into().unwrap())
                })
        });
        let commands: Vec<_> = sites
            .commands
            .iter()
            .flat_map(|c| c.values())
            .flat_map(|&s| loc_span(s))
            .collect();
        let generated: Vec<_> = file
            .names
            .sources
            .keys()
            .flat_map(|&s| loc_span(s))
            .collect();
        let authored: Vec<_> = file.names.sources.values().copied().collect();
        let mut rewritten = vec![0; commands.len() / 4];
        let mut lease = [0; 7];
        let collection = file.collections().first().map(|d| d.span);
        assert!(
            cli_k::cli_loc_create(
                &commands,
                &generated,
                &counts,
                contract_syntax::implicit_notfound(&file),
                collection.is_some(),
                &mut rewritten,
                &mut lease
            )
            .unwrap()
        );
        for (span, id) in sites
            .commands
            .iter_mut()
            .flat_map(|c| c.values_mut())
            .zip(rewritten)
        {
            if id != u32::MAX {
                *span = authored[id as usize];
            }
        }
        let graph_base = crate::sources::graph_base_from_compiled(&sources, root, &file);
        Self {
            lease,
            sites: sites.into(),
            event_streams: sources.manifest.as_ref().map_or_else(
                || Ok(Vec::new()),
                |m| m.event_streams(file.components.first()),
            ),
            sources: sources.into(),
            wrote_notfound: lease[5] != 0,
            collection: (lease[6] != u32::MAX).then_some(collection).flatten(),
            graph_base: graph_base.into(),
            snapshot_input: (lease[2] != u32::MAX)
                .then(|| std::sync::Arc::new((root.to_path_buf(), file))),
        }
    }
    fn loc_columns(&self) -> Vec<u32> {
        self.sources
            .paths()
            .iter()
            .enumerate()
            .flat_map(|(i, _)| {
                let id = u32::try_from(i).unwrap();
                [
                    id,
                    id,
                    self.sources.home(i).map_or(u32::MAX, |_| id),
                    id,
                    id,
                ]
            })
            .collect()
    }
    fn loc_units(&self) -> LocUnits {
        let columns = self.loc_columns();
        let mut dst = vec![0; 1 + columns.len()];
        let app = self
            .sources
            .app_design_source
            .map_or(u32::MAX, |i| i.try_into().unwrap());
        let n = cli_k::cli_loc_sources(&self.lease, &columns, app, &mut dst).unwrap();
        assert_eq!(n as usize, self.sources.paths().len());
        LocUnits(dst)
    }
    /// The design selected by the captured source table.
    pub fn compiled_design(&self) -> Option<&Path> {
        self.loc_units()
            .app()
            .map(|i| self.sources.paths()[i].as_path())
    }
    /// Replace only this map's table after successful path relocation.
    pub fn relocate_sources_through(
        &mut self,
        moves: &[(std::path::PathBuf, std::path::PathBuf)],
    ) -> Result<(), String> {
        let mut next = (*self.sources).clone();
        let result = next.relocate(moves);
        let paths: Vec<_> = (0..next.paths().len() as u32).collect();
        let id = cli_k::cli_loc_relocate(&self.lease, &self.loc_columns(), &paths, result.is_ok())
            .unwrap();
        result?;
        assert_ne!(id, u32::MAX);
        self.sources = next.into();
        self.lease[1] = id;
        Ok(())
    }
    /// Ask the producers only for the operations requested by K.
    pub fn publication_declarations(
        &self,
        plan: &exact_plan::Plan,
        needed_locally: bool,
        check_secondary: bool,
    ) -> Result<Option<PublicationDeclarations>, String> {
        let exports = self
            .loc_units()
            .app()
            .and_then(|id| crate::typescript::design_exports_from(&self.sources.texts[id]));
        let mut widget = None;
        let mut text = None;
        let mut stage = 0;
        let mut error = None;
        loop {
            let mut dst = [0; 5];
            stage = cli_k::cli_loc_publication(
                &self.lease,
                exports.as_ref().map_or(u32::MAX, |_| 0),
                needed_locally,
                check_secondary,
                stage,
                widget.as_ref().map_or(u32::MAX, |_| 1),
                text.as_ref().map_or(u32::MAX, |_| 0),
                error.is_none(),
                &mut dst,
            )
            .unwrap();
            match stage {
                0 => return Ok(None),
                1 => {
                    let (root, file) = self.snapshot_input.as_deref().unwrap();
                    match crate::snapshot::admitted_source_plan(
                        root,
                        file,
                        &self.sources,
                        plan,
                        dst[1] != 0,
                    ) {
                        Ok(value) => widget = value,
                        Err(e) => error = Some(e),
                    }
                }
                2 => {
                    let selected = [Some(plan), widget.as_ref()][dst[0] as usize].unwrap();
                    match crate::typescript_exporting(selected, exports.as_deref(), &[]) {
                        Ok(value) => text = Some(value),
                        Err(e) => error = Some(e),
                    }
                }
                3 => return Err(error.unwrap()),
                4 => {
                    return Ok(Some(PublicationDeclarations {
                        text: [text].into_iter().nth(dst[2] as usize).flatten().unwrap(),
                        replay: dst[3] != 0,
                        widget_sources: if dst[4] == 1 { widget } else { None },
                    }));
                }
                _ => panic!("invalid declaration request"),
            }
        }
    }
}
impl SourceMap {
    fn loc_extents(&self, requests: Vec<Span>) -> Vec<Span> {
        let coordinates = |s: &Span| [s.line, s.col, s.end_col, s.source_id];
        let keys: Vec<_> = self.sites.extents.keys().flat_map(coordinates).collect();
        let values: Vec<_> = self
            .sites
            .extents
            .values()
            .chain(&requests)
            .copied()
            .collect();
        let wanted: Vec<_> = requests.iter().flat_map(coordinates).collect();
        let mut ids = vec![0; requests.len()];
        let n = cli_k::cli_loc_extents(&self.lease, &keys, &wanted, &mut ids).unwrap();
        ids[..usize::try_from(n).unwrap()]
            .iter()
            .map(|&id| values[id as usize])
            .collect()
    }
    fn loc_designs(&self, omissions: bool) -> Vec<(usize, Option<&str>, &str)> {
        let mut homes = vec![];
        let mut windows = vec![];
        // A provider may omit trailing home slots. Use the same
        // source-ID domain as the table even for anonymous units.
        for id in 0..self.sources.paths().len() {
            let bytes = self.sources.home(id).unwrap_or_default().as_bytes();
            windows.extend([homes.len() as u32, bytes.len() as u32]);
            homes.extend_from_slice(bytes);
        }
        let app = self.loc_units().app().map_or(u32::MAX, |i| i as u32);
        let mut rows = vec![0; 3 * self.sources.paths().len()];
        let n = cli_k::cli_loc_designs(
            &self.lease,
            &self.loc_columns(),
            &windows,
            &homes,
            app,
            omissions,
            &mut rows,
        )
        .unwrap();
        rows[..3 * usize::try_from(n).unwrap()]
            .chunks_exact(3)
            .map(|r| {
                (
                    r[0] as usize,
                    self.sources
                        .homes
                        .get(r[1] as usize)
                        .and_then(|s| s.as_deref()),
                    self.sources.texts[r[2] as usize].as_ref(),
                )
            })
            .collect()
    }
}
