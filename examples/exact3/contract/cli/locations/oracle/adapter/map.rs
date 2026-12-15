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

fn loc_error(code: i64) -> String {
    match code {
        -5 => "development sites: invalid line",
        -6 => "development sites: invalid column",
        -7 => "development sites: invalid offset",
        -8 => "development sites: source needs a public identity; name its package",
        -3 => "development sites: source exceeds u32 offsets",
        _ => "development sites: missing source range; rebuild the mapped plan",
    }
    .into()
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
            let (_, (start, end)) = self.write(*pc).ok_or_else(|| loc_error(-2))?;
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
        let files = loc_files(self.compiled_sources().enumerate().filter_map(
            |(i, (path, text))| {
                if path.extension().is_none_or(|ext| ext != "contract")
                    || matches!(
                        self.sources.origins[i],
                        crate::Origin::Builtin | crate::Origin::Pinned(_)
                    )
                {
                    return None;
                }
                Some((self.sources.home(i)?, text))
            },
        ));
        let mut dst = vec![0; 128 + sites.len() * 8];
        loop {
            let rc = if revision {
                cli_k::cli_source_map_development_table_with_uses(
                    plan, &data, &sources, &sites, &files, uses, &mut dst,
                )
            } else {
                cli_k::cli_source_map_verification_table(plan, &data, &sources, &sites, &mut dst)
            }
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

    /// Validate and index a plan-bound development envelope.
    pub fn read_development_table(bytes: &[u8], plan: &[u8]) -> Result<DevelopmentTable, String> {
        let mut index = vec![0; bytes.len() / 37 + 1];
        match cli_k::cli_source_map_read_development_table(bytes, plan, &mut index).unwrap() {
            -4 => {
                return Err(
                    "development sites: plan digest mismatch; rebuild the development bundle"
                        .into(),
                );
            }
            -2 => {
                return Err(
                    "development sites: corrupt table; rebuild the development bundle".into(),
                );
            }
            n => index.truncate(n.try_into().unwrap()),
        }
        let mut digest = [0; 32];
        assert_eq!(
            cli_k::cli_development_table_plan_digest(bytes, &mut digest).unwrap(),
            32
        );
        let mut label = vec![0; 73];
        let n = cli_k::cli_development_table_contract_revision(bytes, &index, &mut label).unwrap();
        let contract_revision = match n {
            0 => None,
            73 => Some(String::from_utf8(label).unwrap()),
            _ => panic!(),
        };
        let word = |p: usize| u32::from_le_bytes(bytes[p..p + 4].try_into().unwrap());
        let entries = index[1..]
            .iter()
            .map(|&p| {
                let p = p as usize;
                let id = u64::from_le_bytes(bytes[p + 1..p + 9].try_into().unwrap());
                let start = p + 13;
                let end = start + word(p + 9) as usize;
                let path = String::from_utf8(bytes[start..end].to_vec()).unwrap();
                (
                    (bytes[p], id),
                    DevelopmentLocation {
                        path,
                        range: [word(end), word(end + 4)],
                        position: std::array::from_fn(|i| word(end + 8 + 4 * i)),
                    },
                )
            })
            .collect();
        Ok(DevelopmentTable {
            plan_digest: digest,
            entries,
            contract_revision,
        })
    }
}

struct LocWalk {
    inst: Vec<u32>,
    copies: Vec<u32>,
    nodes: Vec<u32>,
    hosts: Vec<u32>,
}
impl LocWalk {
    fn new(sites: &Sites) -> Self {
        let mut inst = vec![];
        let mut spans = std::collections::BTreeMap::new();
        for item in &sites.instances {
            let id = spans.len() as u32;
            inst.extend([
                item.parent.unwrap_or(u32::MAX),
                item.span
                    .map_or(u32::MAX, |s| *spans.entry(s).or_insert(id)),
                0,
            ]);
        }
        let mut copies = vec![0; sites.instances.len()];
        let count = cli_k::cli_loc_copies(&inst, &mut copies).unwrap();
        assert_eq!(count, copies.len() as i64);
        let mut nodes = vec![];
        let mut hosts = vec![];
        for node in &sites.nodes {
            nodes.extend([
                node.instance,
                node.parent.unwrap_or(u32::MAX),
                hosts.len() as u32,
                node.slot_hosts.len() as u32,
                node.component_def.map_or(u32::MAX, |d| d.0),
            ]);
            hosts.extend(&node.slot_hosts);
        }
        Self {
            inst,
            copies,
            nodes,
            hosts,
        }
    }
    fn steps(&self, i: usize) -> Option<Vec<(u32, u32, bool)>> {
        let mut seen = vec![0; self.copies.len() + 1];
        let mut steps = vec![0; self.inst.len()];
        let n = cli_k::cli_loc_steps(
            &self.inst,
            &self.copies,
            &self.nodes,
            &self.hosts,
            i.try_into().unwrap(),
            &mut seen,
            &mut steps,
        )
        .unwrap();
        if n == -4 {
            return None;
        }
        Some(
            steps[..usize::try_from(n).unwrap() * 3]
                .chunks_exact(3)
                .map(|r| (r[0], r[1], r[2] != 0))
                .collect(),
        )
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

fn quote(out: &mut Vec<u8>, value: &str) {
    let p = out.len();
    out.resize(p + 6 * value.len() + 2, 0);
    let n = cli_k::cli_loc_quote(value.as_bytes(), &mut out[p..]).unwrap();
    out.truncate(p + usize::try_from(n).unwrap());
}
impl SourceMap {
    fn at_file(out: &mut Vec<u8>, span: Span, file: &str) {
        let p = out.len();
        out.resize(p + 6 * file.len() + 90, 0);
        let n = cli_k::cli_loc_at_file(
            file.as_bytes(),
            span.line,
            span.col,
            span.end_col,
            &mut out[p..],
        )
        .unwrap();
        out.truncate(p + usize::try_from(n).unwrap());
    }
    fn write_declarations(&self, out: &mut Vec<u8>, public: bool) -> Result<(), String> {
        let mut data = vec![];
        let mut rows = vec![];
        let mut counts = vec![];
        for section in [
            &self.sites.slots,
            &self.sites.derives,
            &self.sites.resources,
            &self.sites.actions,
        ] {
            counts.push(section.len() as u32);
            for d in section {
                let s = d.span;
                let file = if public {
                    std::borrow::Cow::Borrowed(self.public_name(s)?)
                } else {
                    self.sources.path(s).to_string_lossy()
                };
                let component = d
                    .component
                    .as_deref()
                    .unwrap_or(&self.sites.instances[d.instance as usize].component);
                for part in [d.name.as_str(), file.as_ref(), component] {
                    rows.extend([data.len() as u32, part.len() as u32]);
                    data.extend_from_slice(part.as_bytes());
                }
                rows.extend([s.line, s.col, s.end_col]);
            }
        }
        let p = out.len();
        out.resize(p + 6 * data.len() + rows.len() * 16 + 100, 0);
        let n =
            cli_k::cli_source_map_declarations_json(&data, &rows, &counts, public, &mut out[p..])
                .unwrap();
        out.truncate(p + usize::try_from(n).unwrap());
        Ok(())
    }
    /// Declaration locations for the journal.
    pub fn declarations_json(&self) -> Result<String, String> {
        let mut dst = vec![];
        self.write_declarations(&mut dst, true)?;
        Ok(String::from_utf8(dst).unwrap())
    }
}

impl SourceMap {
    /// Resolve each use and its uniquely identified outer calls.
    pub fn component_locations(&self) -> Result<ComponentLocations, String> {
        let mut table = ComponentLocations::default();
        if self.sites.component_uses.is_empty() {
            return Ok(table);
        }
        let mut lines = Default::default();
        let mut paths = std::collections::HashMap::new();
        let mut location = |s: Span, end: Span| -> Result<FileRange, String> {
            let file = match paths.entry(s.source_id) {
                std::collections::hash_map::Entry::Occupied(e) => *e.get(),
                std::collections::hash_map::Entry::Vacant(e) => {
                    let name = self.public_name(s)?;
                    let id = table.paths.len() as u32;
                    table.paths.push(name.into());
                    *e.insert(id)
                }
            };
            Ok((file, self.source_range(s, end, &mut lines)?))
        };
        let mut spans = std::collections::BTreeMap::new();
        let mut locations = vec![];
        let mut intern = |s: Span| {
            let next = spans.len() as u32;
            *spans.entry(s).or_insert_with(|| {
                let end = self.sites.extents.get(&s).copied().unwrap_or(s);
                let (file, [a, b]) = location(s, end).unwrap_or((u32::MAX, [0, 0]));
                locations.extend([file, a, b]);
                next
            })
        };
        let mut inst = vec![];
        for i in &self.sites.instances {
            inst.extend([
                i.parent.unwrap_or(u32::MAX),
                i.span.map_or(u32::MAX, &mut intern),
            ]);
        }
        let calls = self
            .sites
            .component_uses
            .iter()
            .map(|&(s, _)| intern(s))
            .collect::<Vec<_>>();
        drop(intern);
        let mut actual = vec![];
        for (&id, &(s, end)) in calls.iter().zip(&self.sites.component_uses) {
            let range = location(s, end)?;
            actual.push(range);
            // An explicit end can differ from the span's default extent.
            // Index calls by first token, and retain their own ranges.
            if locations[3 * id as usize] == u32::MAX {
                return Err(loc_error(-7));
            }
        }
        let mut index = vec![0; 3 * calls.len()];
        let mut chain = vec![0; calls.len()];
        loop {
            match cli_k::cli_source_map_component_locations(
                &calls, &inst, &locations, &mut index, &mut chain,
            )
            .unwrap()
            {
                -1 => chain.resize(chain.len() * 2, 0),
                n if n >= 0 => break,
                _ => return Err(loc_error(-2)),
            }
        }
        for (call, r) in actual.into_iter().zip(index.chunks_exact(3)) {
            let enclosing = (r[2] != u32::MAX).then(|| {
                chain[r[1] as usize..][..r[2] as usize]
                    .iter()
                    .map(|&id| {
                        let i = 3 * id as usize;
                        (locations[i], [locations[i + 1], locations[i + 2]])
                    })
                    .collect::<Box<[_]>>()
            });
            table.ranges.push(UseLocation { call, enclosing });
        }
        Ok(table)
    }
}
