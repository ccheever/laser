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
                    self.nodes[at].props.set(*prop, value.clone());
                }
                (4, StyleOp::SetStyle { patch, .. }) => {
                    self.nodes[at].style.apply_patch(patch);
                }
                (5, _) => {}
                _ => unreachable!(),
            }
        }
        self.resolve_relative();
        Ok(())
    }
    pub fn set_root_font_size(&mut self, px: f32) -> Result<(), String> {
        let change = k::ks_tree_setting(true, px).unwrap();
        if change == 0 {
            return Err(graph_error(1, 0));
        }
        self.document_style.font_size = px;
        self.ios_starts.take();
        if change == 2 {
            self.document_style.mask = self
                .document_style
                .mask
                .minus(StyleMask::of(StyleId::FontSize))
        } else {
            self.document_style.mask.set(StyleId::FontSize)
        }
        self.env.root_font_size = px;
        self.resolve_relative();
        Ok(())
    }
    pub fn set_display_scale(&mut self, scale: f32) -> Result<(), String> {
        if k::ks_tree_setting(false, scale).unwrap() == 0 {
            return Err(graph_error(2, 0));
        }
        self.display_scale = scale;
        self.resolve_relative();
        Ok(())
    }
    pub fn set_segments(
        &mut self,
        cols: u8,
        rows: u8,
        segments: Vec<crate::Rect>,
    ) -> Result<bool, String> {
        let project = |v: &[crate::Rect]| {
            v.iter()
                .map(|r| k::KsRect {
                    xBits: r.x.to_bits(),
                    yBits: r.y.to_bits(),
                    widthBits: r.width.to_bits(),
                    heightBits: r.height.to_bits(),
                })
                .collect::<Vec<_>>()
        };
        let shape = |x: u8, y: u8| u32::from(x) | u32::from(y) << 8;
        let changed = k::ks_tree_segments(
            shape(self.env.cols, self.env.rows),
            shape(cols, rows),
            &project(&self.env.segments),
            &project(&segments),
        )
        .unwrap();
        self.env.cols = cols;
        self.env.rows = rows;
        self.env.segments = segments;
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
            props: &self.nodes[v.props as usize - 1].props,
            style: &self.nodes[v.style as usize - 1].style,
        })
    }
    fn find_prop(&self, id: PropId, key: &str) -> Vec<u32> {
        self.graph
            .order()
            .into_iter()
            .filter(|&i| Graph::matches(self.nodes[i].props.str(id), key))
            .map(|i| self.graph.record(i).id)
            .collect()
    }
    pub fn find_by_id(&self, elem_id: &str) -> Vec<u32> {
        self.find_prop(PropId::Id, elem_id)
    }
    pub fn find_by_test_id(&self, test_id: &str) -> Vec<u32> {
        self.find_prop(PropId::TestId, test_id)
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
        let device = device_pixel(self.display_scale);
        let root = self.document_style.font_size;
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
                next.set_resolved(
                    *id,
                    unit.px(*n, root, f32::from_bits(bits), device, &self.env),
                );
            }
            self.nodes[idx].style = next
        }
    }
}
