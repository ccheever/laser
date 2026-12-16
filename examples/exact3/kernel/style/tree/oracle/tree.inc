impl StyleTree {
    fn kind(&self, idx: usize) -> NodeType {
        NodeType::from_wire(self.graph.record(idx).nodeType as u8).unwrap()
    }
    pub fn apply(&mut self, ops: &[StyleOp]) -> Result<(), String> {
        for op in ops {
            let (tag, id, kind, kids) = match op {
                StyleOp::CreateView { id, node_type } => (0, *id, *node_type as u32, &[][..]),
                StyleOp::SetProp { id, .. } => (1, *id, 0, &[][..]),
                StyleOp::SetStyle { id, .. } => (2, *id, 0, &[][..]),
                StyleOp::SetChildren { id, children } => (3, *id, 0, children.as_slice()),
                StyleOp::AttachRoot { id } => (4, *id, 0, &[][..]),
            };
            let (action, at) = self.graph.push(tag, id, kind, kids)?;
            match (action, op) {
                (1, _) => self.nodes.push(StyleNode::default()),
                (2, _) => self.nodes[at] = StyleNode::default(),
                (3, StyleOp::SetProp { prop, value, .. }) => {
                    self.nodes[at].props.set(*prop, value);
                }
                (4, StyleOp::SetStyle { patch, .. }) => {
                    self.nodes[at].style.apply_patch(patch);
                }
                (5, _) => continue,
                _ => unreachable!(),
            }
            self.project(at);
        }
        self.resolve_relative();
        Ok(())
    }
    pub fn set_segments(
        &mut self,
        cols: u8,
        rows: u8,
        segments: Vec<crate::Rect>,
    ) -> Result<bool, String> {
        let next = rects(&segments);
        let changed = k::ks_tree_grid(
            &mut self.env.live,
            shape(cols, rows),
            &self.env.segments,
            &next,
        )
        .unwrap();
        self.env.segments = next;
        if changed {
            self.resolve_relative()
        }
        Ok(changed)
    }
    pub fn preorder_nodes(&self) -> Vec<StyleNodeRef<'_>> {
        self.graph
            .order()
            .into_iter()
            .map(|i| self.node(self.graph.record(i).id).unwrap())
            .collect()
    }
    pub fn roots(&self) -> Vec<u32> {
        self.graph.roots[..self.graph.head[2] as usize].to_vec()
    }
    pub fn node(&self, id: u32) -> Option<StyleNodeRef<'_>> {
        let v = self.graph.get(id)?;
        Some(StyleNodeRef {
            tree: self,
            idx: v.idx as usize,
            id: v.id,
            node_type: NodeType::from_wire(v.nodeType as u8).unwrap(),
            parent: v
                .parent
                .checked_sub(1)
                .map(|p| self.graph.record(p as usize).id),
            is_root: v.isRoot != 0,
            props: self.nodes[v.props as usize - 1].props.borrow(),
            style: &self.nodes[v.style as usize - 1].style,
        })
    }
    pub fn select_chosen(&self, view: u32) -> Option<Choice> {
        let n = &self.nodes[self.graph.slot(view)?];
        let choices = self.select_choices(view);
        let value = n.props.str(PropId::Value);
        let flags: Vec<_> = choices
            .iter()
            .map(|c| u8::from(Graph::matches(value, &c.value)) | u8::from(c.disabled) << 1)
            .collect();
        let slot = k::ks_tree_selected(&flags).unwrap().checked_sub(1)?;
        choices.get(slot as usize).cloned()
    }
    fn resolve_relative(&mut self) {
        let root = f32::from_bits(self.settings.rootFontBits);
        let env = self.env.read();
        for idx in self.graph.order() {
            if self.nodes[idx].style.relative.is_empty() {
                continue;
            }
            let parent = self
                .parent_idx(idx)
                .map(|i| self.computed_source(i, StyleId::FontSize).font_size);
            let relative: Vec<_> = self.nodes[idx].style.relative.iter().collect();
            let ids: Vec<_> = relative.iter().map(|r| r.0.bit()).collect();
            let mut order = vec![0; ids.len()];
            let split =
                k::ks_tree_relative(StyleId::FontSize.bit(), &ids, &mut order).unwrap() as usize;
            let mut next = self.nodes[idx].style.clone();
            let computed = self.computed_source(idx, StyleId::FontSize).font_size;
            for (position, &i) in order.iter().enumerate() {
                let (id, unit, n) = &relative[i as usize];
                let bits = k::ks_tree_font_basis(
                    position < split,
                    parent.is_some(),
                    next.mask.has(StyleId::FontSize),
                    root.to_bits(),
                    parent.unwrap_or_default().to_bits(),
                    computed.to_bits(),
                    next.font_size.to_bits(),
                )
                .unwrap();
                let reference = f32::from_bits(bits);
                let (tag, argument, sample) = match unit {
                    Unit::Rem => (0, 0, 0.),
                    Unit::Viewport(v) => (1, *v as u32, v.basis(&env)),
                    Unit::Em => (2, 0, 0.),
                    Unit::TextStyle(i) => (3, u32::from(*i), 0.),
                    Unit::Hairline => (4, 0, 0.),
                    Unit::Ramp(i) => (5, u32::from(*i), 0.),
                    Unit::TextStyleAtMost(i) => (6, u32::from(*i), 0.),
                    Unit::FontMath(expr) => {
                        let mut adjusted;
                        let view = if env.root_font_size == root { &env } else {
                            adjusted = env.clone();
                            adjusted.root_font_size = root;
                            &adjusted
                        };
                        (7, 0, expr.value(view, Some(reference)).unwrap_or_default())
                    }
                };
                let entry = k::KsRelativeEntry {
                    row: id.bit(), unit: tag, argument, valueBits: n.to_bits(),
                };
                let px = k::ks_tree_measure(entry, root.to_bits(), bits,
                    self.settings.displayScaleBits, sample.to_bits()).unwrap();
                next.set_resolved(*id, f32::from_bits(px));
            }
            self.nodes[idx].style = next;
            self.project(idx);
        }
    }
}
