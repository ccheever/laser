// Map the borrowed graph to disjoint loans. All row merging, traversal,
// string escaping and output ordering are performed by the K library.
#[derive(Default)]
struct LocLoans {
    bytes: Vec<u8>,
    origins: Vec<u32>,
    children: Vec<u32>,
    bindings: Vec<u32>,
}
fn loc_span(s: Span) -> [u32; 4] {
    [s.source_id, s.line, s.col, s.end_col]
}
impl LocLoans {
    fn put(&mut self, s: &[u8]) -> [u32; 2] {
        let window = [
            self.bytes.len().try_into().unwrap(),
            s.len().try_into().unwrap(),
        ];
        self.bytes.extend_from_slice(s);
        window
    }
    fn opt(&mut self, s: Option<&str>) -> [u32; 2] {
        s.map_or([u32::MAX, 0], |v| self.put(v.as_bytes()))
    }
    fn origin(&mut self, o: &Origin) -> u32 {
        let mut r = [0; 14];
        r[1] = u32::MAX;
        r[5] = u32::MAX;
        r[7] = u32::MAX;
        r[9] = u32::MAX;
        match o {
            Origin::Own(w) | Origin::Class(_, w) => {
                if let Origin::Class(name, _) = o {
                    r[0] = 1;
                    r[5..7].copy_from_slice(&self.put(name.as_bytes()));
                }
                if let Some(w) = w {
                    r[1..5].copy_from_slice(&loc_span(w.span));
                    r[7..9].copy_from_slice(&self.put(w.name.as_bytes()));
                    let attr = contract_syntax::Attr {
                        name: w.name.clone(),
                        span: w.span,
                        written: true,
                        value: contract_syntax::Expr::Str(String::new(), w.span),
                    };
                    let flags = contract_lower::tags::rows(&attr)
                        .iter()
                        .map(|v| v.affects_layout() as u8)
                        .collect::<Vec<_>>();
                    r[12..14].copy_from_slice(&self.put(&flags));
                }
            }
            Origin::Tag => r[0] = 2,
            Origin::State { of, state, span } => {
                r[0] = 3;
                r[1..5].copy_from_slice(&loc_span(*span));
                r[5..7].copy_from_slice(&self.put(state.as_bytes()));
                r[9] = self.origin(of);
            }
            Origin::Folded { base, parts } => {
                r[0] = 4;
                r[9] = base.as_deref().map_or(u32::MAX, |o| self.origin(o));
                let ids = parts
                    .iter()
                    .map(|part| self.origin(part))
                    .collect::<Vec<_>>();
                r[10] = self.children.len() as u32;
                r[11] = ids.len() as u32;
                self.children.extend(ids);
            }
        }
        let index = (self.origins.len() / 14) as u32;
        self.origins.extend(r);
        index
    }
    fn binding(&mut self, row: exact_kernel_style::StyleId, origin: &Origin) {
        let [at, len] = self.put(row.name().as_bytes());
        let id = self.origin(origin);
        self.bindings.extend([row as u32, at, len, id]);
    }
}
impl SourceMap {
    fn loc_declarations(
        &self,
        data: &mut LocLoans,
        public: bool,
    ) -> Result<(Vec<u32>, Vec<u32>), String> {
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
                rows.extend(data.put(d.name.as_bytes()));
                if public {
                    rows.extend(data.put(self.public_name(s)?.as_bytes()));
                } else {
                    rows.extend(data.put(self.sources.path(s).to_string_lossy().as_bytes()));
                }
                rows.extend(
                    data.put(
                        d.component
                            .as_deref()
                            .unwrap_or(&self.sites.instances[d.instance as usize].component)
                            .as_bytes(),
                    ),
                );
                rows.extend([s.line, s.col, s.end_col]);
            }
        }
        Ok((rows, counts))
    }
    /// Declaration locations for the journal.
    pub fn declarations_json(&self) -> Result<String, String> {
        let mut data = LocLoans::default();
        let (rows, counts) = self.loc_declarations(&mut data, true)?;
        let mut dst =
            vec![0; crate::map::loc_capacity(100 + 6 * data.bytes.len() + rows.len() * 16)];
        let n =
            cli_k::cli_source_map_declarations_json(&data.bytes, &rows, &counts, true, &mut dst)
                .unwrap();
        dst.truncate(n.try_into().unwrap());
        Ok(String::from_utf8(dst).unwrap())
    }
    /// Write the full map for the supplied plan.
    pub fn json(&self, plan_bytes: &[u8]) -> String {
        let mut data = LocLoans::default();
        let mut docs = vec![];
        for (i, (path, digest)) in self.sources.digested().enumerate() {
            docs.extend(data.put(path.to_string_lossy().as_bytes()));
            docs.extend(data.put(self.sources.texts[i].as_bytes()));
            docs.extend(data.put(digest.as_bytes()));
            docs.extend(data.opt(self.sources.home(i)));
        }
        let mut inst = vec![];
        for item in &self.sites.instances {
            inst.push(item.parent.unwrap_or(u32::MAX));
            inst.extend(item.span.map_or([u32::MAX, 0, 0, 0], loc_span));
            inst.extend(data.put(item.component.as_bytes()));
        }
        let mut hosts = vec![];
        let mut nodes = vec![];
        for n in &self.sites.nodes {
            nodes.extend([
                n.instance,
                n.parent.unwrap_or(u32::MAX),
                hosts.len() as u32,
                n.slot_hosts.len() as u32,
                n.component_def.map_or(u32::MAX, |v| v.0),
            ]);
            hosts.extend_from_slice(&n.slot_hosts);
            nodes.extend(loc_span(n.span));
            nodes.extend([n.end.line, n.end.end_col]);
            nodes.extend(data.opt(n.part.as_deref()));
            nodes.extend(data.opt(n.library.as_deref()));
            nodes.extend(data.opt(n.button.as_ref().and_then(|b| b.bare_reason.as_deref())));
            nodes.extend([(data.bindings.len() / 4) as u32, n.rows.len() as u32]);
            for (style, origin) in &n.rows {
                data.binding(*style, origin);
            }
            let first = data.bindings.len();
            for (_, look) in &n.looks {
                for (style, origin) in look {
                    data.binding(*style, origin);
                }
            }
            nodes.push(((data.bindings.len() - first) / 4) as u32);
        }
        let mut uses = vec![];
        for &(s, e) in &self.sites.component_uses {
            uses.extend(loc_span(s));
            uses.extend([e.line, e.end_col]);
        }
        let (decls, counts) = self.loc_declarations(&mut data, false).unwrap();
        let mut dst = vec![0; crate::map::loc_capacity(256 + self.sites.nodes.len() * 512)];
        loop {
            let n = cli_k::cli_source_map_json(
                plan_bytes,
                &data.bytes,
                &docs,
                &inst,
                &nodes,
                &hosts,
                &data.origins,
                &data.children,
                &data.bindings,
                &decls,
                &counts,
                &uses,
                &mut vec![0; 3 * (inst.len() / 7)],
                &mut vec![0; 5 * (nodes.len() / 20)],
                &mut vec![0; inst.len() / 7],
                &mut vec![0; 3 * (inst.len() / 7)],
                &mut dst,
            )
            .unwrap();
            if n == -1 {
                dst.resize(crate::map::loc_grow(dst.len()), 0);
                continue;
            }
            dst.truncate(n.try_into().unwrap());
            return String::from_utf8(dst).unwrap();
        }
    }
}
