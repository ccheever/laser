const NONE: u32 = u32::MAX;

impl CaptureSites {
    fn wire(self) -> (u32, bool) {
        match self {
            Self::None => (0, false),
            Self::Mapped => (1, false),
            Self::WithOmissions => (2, false),
            Self::Admission => (3, false),
            Self::Verification => (4, false),
            Self::Selection => (5, false),
            Self::Publication { omissions } => (6, omissions),
        }
    }

    /// Whether the lowering job needs a site map.
    pub fn is_mapped(self) -> bool {
        let result = cl_ffi::cl_capture_sites_is_mapped(self.wire().0).unwrap();
        if let Ok(path) = std::env::var("CL_SITES_TRACE") {
            if !std::path::Path::new(&path).exists() {
                std::fs::write(path, "cl_capture_sites_is_mapped").unwrap();
            }
        }
        result
    }
}
impl From<bool> for CaptureSites {
    fn from(mapped: bool) -> Self {
        match cl_ffi::cl_capture_sites_from(mapped).unwrap() {
            0 => Self::None,
            2 => Self::WithOmissions,
            _ => unreachable!(),
        }
    }
}

impl Origin {
    fn projection(&self) -> (Vec<u8>, Vec<Option<&Written>>, &str) {
        let mut path = vec![];
        let mut attrs = vec![];
        let mut label = "";
        let mut current = Some(self);
        while let Some(row) = current {
            let (tag, next, written) = match row {
                Origin::Own(w) => (0, None, w.as_ref()),
                Origin::Class(name, w) => {
                    label = name;
                    (1, None, w.as_ref())
                }
                Origin::Tag => (2, None, None),
                Origin::State { of, .. } => (3, Some(of.as_ref()), None),
                Origin::Folded { base, .. } => (4, base.as_deref(), None),
            };
            path.push(tag);
            attrs.push(written);
            current = next;
        }
        (path, attrs, label)
    }

    /// Spelling for the development map.
    pub fn label(&self) -> String {
        let (path, _, label) = self.projection();
        let mut bytes = vec![0; 6 + label.len()];
        let n = cl_ffi::cl_origin_label(&path, label.as_bytes(), &mut bytes).unwrap();
        assert_ne!(n, NONE);
        bytes.truncate(n as usize);
        String::from_utf8(bytes).unwrap()
    }

    /// Authored attribute for this binding.
    pub fn written(&self) -> Option<&Written> {
        let (path, attrs, _) = self.projection();
        let id = cl_ffi::cl_origin_written(&path).unwrap();
        attrs.get(id as usize).copied().flatten()
    }
}

impl Sites {
    pub(crate) fn record_bindings(
        &mut self,
        node: exact_plan::NodesId,
        plan: &exact_plan::Plan,
        attrs: &[contract_syntax::Attr],
        bindings: &[BindingsRow],
        origins: &[Origin],
    ) {
        let Some(spans) = self.binding_spans.as_mut() else {
            return;
        };
        let props: Vec<_> = bindings
            .iter()
            .zip(origins)
            .enumerate()
            .flat_map(|(i, (b, o))| {
                let literal = match cl_ffi::cl_sites_literal_request(
                    b.kind as u32,
                    spans.literal_props,
                    b.expr.offset,
                    b.expr.len,
                    u64::try_from(plan.code.len()).unwrap(),
                )
                .unwrap()
                {
                    0 => false,
                    1 => exact_plan::bytecode::is_literal(plan, plan.code(b.expr)),
                    2 => {
                        let _ = plan.code(b.expr);
                        panic!("binding range refused");
                    }
                    _ => unreachable!(),
                };
                [
                    b.kind as u32,
                    b.id as u32,
                    o.written()
                        .map_or(NONE, |_| u32::try_from(i).expect("projection exceeds u32")),
                    literal as u32,
                ]
            })
            .collect();
        let events: Vec<_> = attrs
            .iter()
            .enumerate()
            .flat_map(|(i, a)| {
                [
                    a.written as u32,
                    exact_plan::EventKind::from_name(&a.name).map_or(NONE, |e| e as u32),
                    u32::try_from(i).expect("projection exceeds u32"),
                ]
            })
            .collect();
        let mut dst = vec![0; props.len() + attrs.len() * 4];
        let n = cl_ffi::cl_sites_record_bindings(
            node.0,
            spans.literal_props,
            !plan.node(node).handlers.is_empty(),
            &props,
            &events,
            &mut dst,
        )
        .unwrap();
        assert_ne!(n, NONE, "binding projection refused");
        for row in dst[..n as usize].chunks_exact(4) {
            let i = row[3] as usize;
            match row[0] {
                0 => {
                    spans.props.insert(
                        (row[1], u16::try_from(row[2]).unwrap()),
                        origins[i].written().unwrap().span,
                    );
                }
                1 => {
                    spans.events.insert((row[1], row[2]), attrs[i].span);
                }
                _ => unreachable!(),
            }
        }
    }

    pub(crate) fn shared_body(&mut self, body: &Component, instances: Option<&[Instance]>) -> u32 {
        let base = u32::try_from(self.instances.len()).expect("projection exceeds u32");
        let mut values = vec![(&body.name, None)];
        let mut rows = vec![];
        if let Some(items) = instances {
            for item in items {
                let i = u32::try_from(values.len()).expect("projection exceeds u32");
                // MAX shares the absent wire value. At a positive base
                // this particular present input always overflows.
                assert!(
                    item.parent != Some(NONE) || cl_ffi::cl_sites_parent_fits(base, NONE).unwrap(),
                    "attempt to add with overflow"
                );
                values.push((&item.component, item.span));
                rows.extend([
                    i,
                    item.parent.unwrap_or(NONE),
                    item.span.map_or(NONE, |_| i),
                ]);
            }
        } else {
            for node in Node::walk(&body.view) {
                if let Node::Use { name, span, .. } = node {
                    let i = u32::try_from(values.len()).expect("projection exceeds u32");
                    values.push((name, Some(*span)));
                    rows.extend([i, NONE, i]);
                } else {
                    rows.extend([NONE; 3]);
                }
            }
        }
        let mut dst = vec![0; rows.len() + 3];
        let n = cl_ffi::cl_sites_shared_body(
            base,
            0,
            instances.is_some(),
            self.capture_uses,
            &rows,
            &mut dst,
        )
        .unwrap();
        assert_ne!(n, NONE, "invalid or overflowing instance projection");
        for (i, row) in dst[..n as usize].chunks_exact(3).enumerate() {
            self.instances.push(Instance {
                component: values[row[0] as usize].0.clone(),
                // Retain the presence bit when the rebased sum is MAX.
                parent: instances
                    .map_or(row[1] != NONE, |rows| rows[i].parent.is_some())
                    .then_some(row[1]),
                span: values.get(row[2] as usize).and_then(|v| v.1),
            });
        }
        base
    }

    /// Whether to retain caller spans.
    pub fn captures_callers(&self) -> bool {
        cl_ffi::cl_sites_captures_callers(self.capture_uses).unwrap()
    }

    pub(crate) fn region(&mut self, tag: u32, span: Span, active: Option<u32>) {
        let extent = self.extents.get(&span).copied();
        let spans = [Some(span), extent];
        let mut row = [0; 3];
        assert_eq!(
            cl_ffi::cl_sites_region(
                0,
                active.unwrap_or(NONE),
                self.region_tags.get(&tag).copied().unwrap_or(NONE),
                extent.map_or(NONE, |_| 1),
                &mut row
            )
            .unwrap(),
            0
        );
        self.regions.push(row[0]);
        self.region_spans.push((
            spans[row[1] as usize].unwrap(),
            spans[row[2] as usize].unwrap(),
        ));
    }

    pub(crate) fn declared(
        file: &contract_syntax::File,
        ex: &Expanded,
        capture: CaptureSites,
    ) -> Sites {
        let (tag, omissions) = capture.wire();
        let mask = cl_ffi::cl_sites_capture(tag, omissions).unwrap();
        let mut spans = vec![];
        let mut rows = vec![];
        let mut text = String::new();
        let mut push =
            |kind: u32, name: &str, span: Span, source: Option<&str>, tool: Option<Span>| {
                let i = u32::try_from(spans.len()).expect("projection exceeds u32");
                spans.push(span);
                let start = u32::try_from(text.len()).expect("projection exceeds u32");
                text.push_str(name);
                let offset = u32::try_from(text.len()).expect("projection exceeds u32");
                text.push_str(source.unwrap_or_default());
                spans.extend(tool);
                rows.extend([
                    kind,
                    start,
                    u32::try_from(name.len()).expect("projection exceeds u32"),
                    i,
                    source.map_or(NONE, |_| offset),
                    source.map_or(0, |s| {
                        u32::try_from(s.len()).expect("projection exceeds u32")
                    }),
                    tool.map_or(NONE, |_| i + 1),
                ]);
            };
        let r = &ex.root;
        for v in &r.states {
            push(0, &v.name, v.span, None, None);
        }
        for v in &r.mutations {
            push(1, &v.name, v.span, None, None);
        }
        for v in &r.derives {
            push(2, &v.name, v.span, None, None);
        }
        for v in &r.resources {
            push(
                3,
                &v.name,
                v.span,
                v.placeholder.as_ref().map(|p| p.source.as_str()),
                None,
            );
        }
        for v in &r.actions {
            push(4, &v.name, v.span, None, None);
        }
        for v in &r.tasks {
            push(5, "", v.span, None, None);
        }
        for v in &r.sequences {
            push(6, "", v.span, None, None);
        }
        for v in &r.tools {
            push(7, "", v.span, None, Some(file.names.name(v.span)));
        }
        let mut dst = vec![0; rows.len() * 2];
        let mut names = vec![0; text.len() * 2 + 5 * r.resources.len()];
        let n = cl_ffi::cl_sites_declared(
            &rows,
            &ex.state_instances,
            &ex.action_instances,
            text.as_bytes(),
            mask & 16 != 0,
            &mut dst,
            &mut names,
        )
        .unwrap();
        assert_ne!(n, NONE, "declaration projection refused");
        let mut result = Sites {
            capture_omissions: mask & 1 != 0,
            capture_uses: mask & 2 != 0,
            surface_signatures: (mask & 4 != 0).then(Default::default),
            binding_spans: (mask & 8 != 0).then(|| BindingSpans {
                literal_props: mask & 16 != 0,
                ..Default::default()
            }),
            translations: (mask & 16 != 0).then(Default::default),
            commands: (mask & 8 != 0).then(Default::default),
            selections: vec![],
            selection_program: None,
            attribute_arms: vec![],
            arm_program: vec![],
            pending: vec![],
            #[cfg(test)]
            authored_attribute_entries: 0,
            extents: file.names.extents.clone(),
            instances: ex.instances.clone(),
            region_tags: ex.region_instances.clone(),
            component_uses: vec![],
            regions: vec![],
            region_spans: vec![],
            nodes: vec![],
            writes: vec![],
            slots: vec![],
            derives: vec![],
            resources: vec![],
            actions: vec![],
            timers: vec![],
            sequences: vec![],
            tool_names: Box::default(),
        };
        let string =
            |a: u32, b: u32| String::from_utf8(names[a as usize..b as usize].to_vec()).unwrap();
        let mut tools = vec![];
        for row in dst[..n as usize].chunks_exact(7) {
            let span = spans[row[3] as usize];
            let value = Declared {
                name: string(row[1], row[2]),
                span,
                instance: row[4],
                component: (row[5] != NONE).then(|| string(row[5], row[6])),
            };
            match row[0] {
                0 => result.slots.push(value),
                2 => result.derives.push(value),
                3 => result.resources.push(value),
                4 => result.actions.push(value),
                5 => result.timers.push(span),
                6 => result.sequences.push(span),
                7 => tools.push(span),
                _ => unreachable!(),
            }
        }
        result.tool_names = tools.into_boxed_slice();
        result
    }
}
pub(crate) fn node_site(
    span: Span,
    instance: u32,
    parent: Option<u32>,
    button: Option<ButtonSite>,
    bindings: &[BindingsRow],
    origins: &[Origin],
    looks: Vec<(&'static str, Vec<(StyleId, Origin)>)>,
) -> NodeSite {
    let mut dst = [0; 12];
    assert_eq!(
        cl_ffi::cl_sites_record(
            0,
            instance,
            parent.unwrap_or(NONE),
            button.as_ref().map_or(NONE, |_| 0),
            1,
            2,
            0,
            &mut dst
        )
        .unwrap(),
        0
    );
    let spans = [span];
    let optional = |id: u32| (id != NONE).then_some(id);
    assert_eq!(
        [dst[5], dst[6], dst[7], dst[8], dst[10], dst[11]],
        [0, 1, 0, 2, NONE, NONE]
    );
    NodeSite {
        span: spans[dst[0] as usize],
        end: spans[dst[1] as usize],
        instance: dst[2],
        component_def: optional(dst[3]).map(exact_plan::ComponentDefsId),
        parent: optional(dst[4]),
        slot_hosts: vec![],
        rows: style_rows(bindings, origins),
        omitted: vec![],
        looks,
        button: optional(dst[9]).and(button),
        part: None,
        library: None,
    }
}
pub(crate) fn style_rows(bindings: &[BindingsRow], origins: &[Origin]) -> Vec<(StyleId, Origin)> {
    let input: Vec<_> = bindings
        .iter()
        .flat_map(|b| [b.kind as u32, b.id as u32])
        .collect();
    let mut output = vec![0; input.len()];
    let n = cl_ffi::cl_sites_style_rows(
        &input,
        u32::try_from(origins.len()).expect("projection exceeds u32"),
        &mut output,
    )
    .unwrap();
    assert_ne!(n, NONE, "style projection refused");
    output[..n as usize]
        .chunks_exact(2)
        .map(|r| {
            (
                StyleId::from_bit(r[0]).unwrap(),
                origins[r[1] as usize].clone(),
            )
        })
        .collect()
}
