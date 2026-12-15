use crate::template::span;
use exact_sdui_wire::InterpPart;
fn pack_nodes(nodes: &[WireNode]) -> (Vec<u8>, Vec<u64>) {
    fn blob(pool: &mut Vec<u8>, v: &[u8]) -> u64 {
        let i = pool.len() as u64;
        pool.extend(v);
        i | ((v.len() as u64) << 32)
    }
    let mut pool = vec![];
    let mut t = vec![0; 8];
    let mut indices = vec![];
    for node in nodes {
        t.extend([
            node.parent as u64,
            node.kind as u64,
            node.template_id as u64,
            node.style_rule as u64,
            node.attrs.len() as u64,
        ]);
        for attr in &node.attrs {
            use NodeAttr::*;
            match attr {
                TextSink { sink, expr } => {
                    t.extend([0, *sink as u64]);
                    tape(expr, &mut t, &mut pool, &mut indices)
                }
                NumericProp { prop, value } => t.extend([1, *prop as u64, value.to_bits()]),
                BindingCell(x) => t.extend([2, *x as u64]),
                FormatHint(x) => t.extend([3, *x as u64]),
                ChartSpec { mark, series_idx } => t.extend([4, *mark as u64, *series_idx as u64]),
                EachTable(x) => t.extend([5, *x as u64]),
                Visibility(e) => {
                    t.push(6);
                    tape(e, &mut t, &mut pool, &mut indices)
                }
                IslandRef {
                    component_id,
                    slot_name,
                    fallback_node,
                } => t.extend([
                    7,
                    span(&mut pool, component_id),
                    span(&mut pool, slot_name),
                    fallback_node.unwrap_or(u16::MAX) as u64,
                ]),
                ForbiddenStringSink(v) => t.extend([8, span(&mut pool, v)]),
                MathAst(v) => t.extend([9, blob(&mut pool, v)]),
                DiagramSpec(v) => t.extend([10, blob(&mut pool, v)]),
                VectorScene(v) => t.extend([11, blob(&mut pool, v)]),
            }
        }
        match &node.action {
            NodeAction::None => t.push(0),
            NodeAction::Local { assignments, emit } => {
                t.extend([1, assignments.len() as u64]);
                for x in assignments {
                    t.push(x.target_cell as u64);
                    tape(&x.expr, &mut t, &mut pool, &mut indices)
                }
                t.push(emit.is_some() as u64);
                if let Some((name, fields)) = emit {
                    t.extend([span(&mut pool, name), fields.len() as u64]);
                    for (k, v) in fields {
                        t.push(span(&mut pool, k));
                        tape(v, &mut t, &mut pool, &mut indices)
                    }
                }
            }
            NodeAction::ServerAction {
                action_name,
                envelope_digest,
            } => t.extend([2, span(&mut pool, action_name), *envelope_digest]),
        }
    }
    t.push(0);
    (pool, t)
}
impl ScreenBuilder {
    pub fn new(
        screen_id: impl Into<String>,
        title: impl Into<String>,
        envelope_digest: u64,
    ) -> Self {
        let (screen_id, title) = (screen_id.into(), title.into());
        let mut pool = vec![];
        let a = span(&mut pool, &screen_id);
        let b = span(&mut pool, &title);
        let mut cursor = [0; 6];
        assert!(
            ss_bindings::ffi::ss_builder_new(&pool, a, b, envelope_digest, &mut cursor).unwrap()
        );
        Self {
            screen_id,
            title,
            envelope_digest: cursor[2],
            nodes: Vec::with_capacity(cursor[3] as usize),
            deferred_slots: Vec::with_capacity(cursor[5] as usize),
        }
    }
    fn add(&mut self, parent: u16, kind: u32, x: String, y: String, fb: Option<u16>) -> u16 {
        let mut pool = vec![];
        let mut t = [0; 16];
        let mut def = [0; 2];
        let first = span(&mut pool, &x);
        let second = span(&mut pool, &y);
        let mut cursor = [
            0,
            0,
            self.envelope_digest,
            self.nodes.len() as u64,
            0,
            self.deferred_slots.len() as u64,
        ];
        let r = ss_bindings::ffi::ss_builder_append(
            &pool,
            parent.into(),
            kind,
            first,
            second,
            fb.unwrap_or(u16::MAX).into(),
            &mut cursor,
            &mut t,
            &mut def,
        )
        .unwrap();
        assert_ne!(r >> 32, 0);
        let string = |w: u64| {
            let i = w as u32 as usize;
            std::str::from_utf8(&pool[i..i + (w >> 32) as usize])
                .unwrap()
                .to_owned()
        };
        let mut pos = 5;
        let mut attrs = Vec::new();
        for _ in 0..t[4] {
            match t[pos] {
                0 => {
                    attrs.push(NodeAttr::TextSink {
                        sink: t[pos + 1] as u8,
                        expr: FormulaExpr::Lit(ScalarValue::Str(string(t[pos + 4]))),
                    });
                    pos += 5;
                }
                7 => {
                    attrs.push(NodeAttr::IslandRef {
                        component_id: string(t[pos + 1]),
                        slot_name: string(t[pos + 2]),
                        fallback_node: (t[pos + 3] != 65535).then_some(t[pos + 3] as u16),
                    });
                    pos += 4;
                }
                _ => unreachable!(),
            }
        }
        let action = match t[pos] {
            0 => NodeAction::None,
            2 => NodeAction::ServerAction {
                action_name: string(t[pos + 1]),
                envelope_digest: t[pos + 2],
            },
            _ => unreachable!(),
        };
        let kind = match t[1] {
            0 => NodeKind::Column,
            1 => NodeKind::Row,
            4 => NodeKind::Text,
            6 => NodeKind::Button,
            128 => NodeKind::ComponentIsland,
            129 => NodeKind::DeferredSlot,
            _ => unreachable!(),
        };
        self.nodes.push(WireNode {
            parent: t[0] as u16,
            kind,
            template_id: t[2] as u32,
            style_rule: t[3] as u16,
            attrs,
            action,
        });
        if cursor[5] as usize != self.deferred_slots.len() {
            self.deferred_slots.push((string(def[0]), def[1] as u16))
        }
        r as u16
    }
    pub fn column(&mut self, parent: u16) -> u16 {
        self.add(parent, 0, String::new(), String::new(), None)
    }
    pub fn row(&mut self, parent: u16) -> u16 {
        self.add(parent, 1, String::new(), String::new(), None)
    }
    pub fn text(&mut self, parent: u16, content: impl Into<String>) -> u16 {
        self.add(parent, 4, content.into(), String::new(), None)
    }
    pub fn island(
        &mut self,
        parent: u16,
        component_id: impl Into<String>,
        slot_name: impl Into<String>,
        fallback_node: Option<u16>,
    ) -> u16 {
        self.add(
            parent,
            128,
            component_id.into(),
            slot_name.into(),
            fallback_node,
        )
    }
    pub fn deferred_slot(
        &mut self,
        parent: u16,
        slot_id: impl Into<String>,
        fallback_text: impl Into<String>,
    ) -> u16 {
        self.add(parent, 129, slot_id.into(), fallback_text.into(), None)
    }
    pub fn button_server_action(
        &mut self,
        parent: u16,
        label: impl Into<String>,
        action_name: impl Into<String>,
    ) -> u16 {
        self.add(parent, 6, label.into(), action_name.into(), None)
    }
    pub fn try_encode_skeleton(&self, version: u32) -> Result<(u64, Vec<u8>), WireError> {
        let (pool, mut t) = pack_nodes(&self.nodes);
        let mut bytes = vec![0; pool.len() + 8 * t.len() + 64];
        let r = ss_bindings::ffi::ss_screen_builder_try_encode_skeleton(
            &pool,
            version,
            self.nodes.len() as u32,
            &mut t,
            &mut bytes,
        )
        .unwrap();
        if r as u32 != 0 {
            use WireError::*;
            return Err([
                InvalidTag,
                ProfileMismatch,
                BadVersion,
                Truncated,
                InvalidTag,
                BudgetExceeded,
                CyclicParent,
                DepthExceeded,
                CyclicFormula,
                DuplicateAssignTarget,
                NonTextStringSink,
                NestedTableScan,
                OpLimitExceeded,
                InvalidUtf8,
                TrailingBytes,
                InvalidStyleIr,
                UnsupportedNodeKind,
            ][r as u32 as usize]);
        }
        bytes.truncate((r >> 32) as usize);
        Ok((t[1], bytes))
    }
}
