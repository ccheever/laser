/// Hex digest of the encoded plan.
pub fn plan_digest(bytes: &[u8]) -> String {
    let mut dst = vec![0; 64];
    assert_eq!(cli_k::cli_plan_digest(bytes, &mut dst).unwrap(), 64);
    String::from_utf8(dst).unwrap()
}

fn loc_files<'a>(files: impl IntoIterator<Item = (&'a str, &'a str)>) -> Vec<u8> {
    let mut data = Vec::new();
    for (path, source) in files {
        for field in [path, source] {
            data.extend(u32::try_from(field.len()).unwrap().to_le_bytes());
            data.extend(field.as_bytes());
        }
    }
    data
}

/// Canonical revision of the supplied Contract sources.
pub fn contract_revision<'a>(files: impl IntoIterator<Item = (&'a str, &'a str)>) -> [u8; 32] {
    let mut dst = [0; 32];
    assert_eq!(
        cli_k::cli_contract_revision(&loc_files(files), &mut dst).unwrap(),
        32
    );
    dst
}

/// Public revision label.
pub fn contract_revision_label(revision: &[u8; 32]) -> String {
    let mut dst = vec![0; 73];
    assert_eq!(
        cli_k::cli_contract_revision_label(revision, &mut dst).unwrap(),
        73
    );
    String::from_utf8(dst).unwrap()
}

pub(crate) fn public_path(path: &str) -> bool {
    cli_k::cli_public_path(path.as_bytes()).unwrap()
}

impl SourceMap {
    fn written_there(
        &self,
        _: &mut std::collections::HashMap<u32, Vec<usize>>,
        w: &contract_lower::Written,
    ) -> bool {
        self.sources
            .texts
            .get(w.span.source_id as usize)
            .is_some_and(|text| {
                cli_k::cli_written_there(
                    text.as_bytes(),
                    w.name.as_bytes(),
                    w.span.line,
                    w.span.col,
                )
                .unwrap()
            })
    }

    fn source_range(
        &self,
        span: Span,
        end: Span,
        _: &mut std::collections::HashMap<u32, Vec<usize>>,
    ) -> Result<[u32; 2], String> {
        let text = &self.sources.texts[span.source_id as usize];
        let mut dst = [0; 2];
        let rc = cli_k::cli_source_range(
            text.as_bytes(),
            span.line,
            span.col,
            end.line,
            end.end_col,
            &mut dst,
        )
        .unwrap();
        if rc < 0 {
            return Err(loc_error(rc));
        }
        Ok(dst)
    }

    fn encode_sites(&self, plan: &[u8], uses: bool, revision: bool) -> Result<Vec<u8>, String> {
        let mut sources = vec![];
        let mut data = vec![];
        for (i, text) in self.sources.texts.iter().enumerate() {
            for field in [self.sources.home(i).unwrap_or(""), text.as_ref()] {
                sources.extend([data.len() as u32, field.len() as u32]);
                data.extend(field.as_bytes());
            }
        }
        let mut sites = vec![];
        let mut add = |kind: u8, id: u64, span: Span, end: Span| {
            sites.extend([
                kind as u64,
                id,
                span.source_id as u64,
                span.line as u64,
                span.col as u64,
                end.line as u64,
                end.end_col as u64,
            ]);
        };
        for (id, node) in self.sites.nodes.iter().enumerate() {
            add(0, id as u64, node.span, node.end);
        }
        for (pc, _) in &self.sites.writes {
            let (_, (start, end)) = self.write(*pc).ok_or_else(|| loc_error(-9))?;
            add(1, *pc, start, end);
        }
        for (id, &(a, b)) in self.sites.region_spans.iter().enumerate() {
            add(2, id as u64, a, b);
        }
        for (id, &(a, b)) in self.sites.component_uses.iter().enumerate() {
            add(8, id as u64, a, b);
        }
        for (kind, id, a, b) in self.style_sites(plan)? {
            add(kind, id, a, b);
        }
        let mut meta = vec![];
        for (i, (path, _)) in self.compiled_sources().enumerate() {
            let ext = path.extension().unwrap_or_default().as_encoded_bytes();
            let tag = match self.sources.origins[i] {
                crate::Origin::Builtin => 1,
                crate::Origin::Pinned(_) => 2,
                _ => 0,
            };
            meta.extend([
                data.len() as u32,
                ext.len() as u32,
                tag,
                self.sources.home(i).is_some() as u32,
            ]);
            data.extend_from_slice(ext);
        }
        let mut dst = vec![0; 128 + sites.len() * 8];
        loop {
            let rc = cli_k::cli_loc_snapshot(
                plan, &data, &sources, &meta, &sites, uses, revision, &mut dst,
            )
            .unwrap();
            if rc == -1 {
                dst.resize(dst.len() * 2, 0);
                continue;
            }
            if rc < 0 {
                return Err(loc_error(rc));
            }
            dst.truncate(rc as usize);
            return Ok(dst);
        }
    }
}
impl SourceMap {
    /// Count the retained call and inline expansion records.
    pub fn caller_record_count(&self) -> usize {
        let instances = self
            .sites
            .instances
            .iter()
            .flat_map(|i| [i.parent.unwrap_or(u32::MAX), i.span.map_or(u32::MAX, |_| 0)])
            .collect::<Vec<_>>();
        let calls = vec![0; self.sites.component_uses.len()];
        cli_k::cli_source_map_caller_record_count(&calls, &instances)
            .unwrap()
            .try_into()
            .unwrap()
    }
}
