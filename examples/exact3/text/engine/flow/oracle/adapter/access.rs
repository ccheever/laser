impl ItemKind {
    fn tag_and_flag(&self) -> (u32, u32) {
        match *self {
            Self::Text => (0,0),
            Self::InlineBoxStart {paint_only, ..} => (1,paint_only as u32),
            Self::InlineBoxEnd {..} => (2,0),
            Self::EmptyInline {decorated} => (3,decorated as u32),
            Self::AtomicInline {out_of_flow, ..} => (4,out_of_flow as u32),
            Self::ForcedBreak => (5,0),
            Self::Tab => (6,0),
            Self::SoftHyphen => (7,0),
            Self::BidiControl(ch) => (8,ch as u32),
        }
    }

    pub fn glyphless_interval(&self) -> bool {
        let (tag, payload) = self.tag_and_flag();
        engine_k::te_item_kind_glyphless_interval(tag, payload).unwrap()
    }

    pub(crate) fn place(&self) -> bool {
        let (kind, flag) = self.tag_and_flag();
        kind == 4 && flag != 0
    }
}

impl Flow {
    pub(crate) fn push_raw(&mut self, ch: char, source: Range<usize>, style: usize, kind: ItemKind) {
        let byte = self.text.len().try_into().unwrap();
        let (tag, payload) = kind.tag_and_flag();
        let start = source.start.try_into().unwrap();
        let end = source.end.try_into().unwrap();
        let style = style.try_into().unwrap();
        let plan = engine_k::te_flow_raw_plan(byte, ch as u32, tag, u32::from(payload != 0),
                                              start, end, style).unwrap();
        assert_ne!(plan, u64::MAX);
        let flags = plan >> 32;
        let index = self.cells.len().try_into().unwrap();
        if let ItemKind::AtomicInline {node,width,height,baseline,vertical_align,out_of_flow} = kind {
            self.atomics.push((index, AtomicCell {node,width,height,baseline,vertical_align,out_of_flow}));
        }
        if self.sources.is_empty() && flags & 1 != 0 {
            self.sources.extend(self.cells.iter().map(|c| {
                let pair = engine_k::te_flow_source_pair(c.byte, c.ch_and_tag, 0, 0, false).unwrap();
                (pair as u32, (pair >> 32) as u32)
            }));
        }
        if flags & 1 != 0 || !self.sources.is_empty() { self.sources.push((start,end)); }
        if flags & 2 != 0 || !self.cell_styles.is_empty() {
            self.cell_styles.resize(self.cells.len(), 0);
            self.cell_styles.push(style);
        }
        self.has_paint_positions |= flags & 4 != 0;
        self.has_place |= flags & 8 != 0;
        if flags & 16 != 0 { self.space_or_hyphen_shapes.push(index); }
        self.text.push(ch);
        self.cells.push(Cell {byte, ch_and_tag:plan as u32});
    }

    pub(crate) fn push_copied_cell(&mut self, source: &Flow, i: usize) {
        self.push_raw(source.cells[i].ch(), source.source(i), source.style(i), source.cell_kind(i));
    }

    pub fn source(&self, i: usize) -> Range<usize> {
        let c = self.cells[i];
        let (start,end) = self.sources.get(i).copied().unwrap_or_default();
        let pair = engine_k::te_flow_source_pair(c.byte, c.ch_and_tag, start, end,
                                                 !self.sources.is_empty()).unwrap();
        pair as u32 as usize..(pair >> 32) as usize
    }

    pub fn source_start(&self, i: usize) -> usize { self.source(i).start }
    pub fn source_end(&self, i: usize) -> usize { self.source(i).end }

    pub fn atomic(&self, i: usize) -> Option<&AtomicCell> {
        let keys: Vec<_> = self.atomics.iter().map(|a| a.0).collect();
        let at = engine_k::te_flow_atomic_slot(&keys, i as u32).unwrap();
        self.atomics.get(usize::try_from(at).ok()?).map(|a| &a.1)
    }

    pub fn cell_kind(&self, i: usize) -> ItemKind {
        let kind = engine_k::te_flow_item_kind(self.cells[i].ch_and_tag).unwrap();
        match kind.tag {
            0 => ItemKind::Text,
            3 => ItemKind::EmptyInline {decorated: kind.payload != 0},
            4 => {
                let a = self.atomic(i).expect("atomic cell payload");
                ItemKind::AtomicInline {node:a.node, width:a.width, height:a.height, baseline:a.baseline,
                                        vertical_align:a.vertical_align, out_of_flow:a.out_of_flow}
            }
            5 => ItemKind::ForcedBreak,
            6 => ItemKind::Tab,
            7 => ItemKind::SoftHyphen,
            8 => ItemKind::BidiControl(char::from_u32(kind.payload).unwrap()),
            _ => unreachable!(),
        }
    }

    fn edge_keys(&self) -> Vec<u32> {
        self.edges.iter().map(|e| e.bytes.start.try_into().unwrap()).collect()
    }

    pub(crate) fn edges_at(&self, byte: usize) -> impl Iterator<Item = &Item> {
        let span = engine_k::te_flow_edge_range(&self.edge_keys(), byte as u64).unwrap();
        self.edges[span.start as usize..(span.start + span.count) as usize].iter()
    }

    pub(crate) fn opening_decorations_at(&self, byte: usize) -> impl Iterator<Item = bool> + '_ {
        self.edges_at(byte).filter_map(|edge| {
            let (kind, paint) = edge.kind.tag_and_flag();
            let value = engine_k::te_flow_decoration(kind, paint!=0).unwrap();
            (value >= 0).then_some(value != 0)
        })
    }

    pub(crate) fn opens_inline_at(&self, byte: usize) -> bool {
        self.opening_decorations_at(byte).next().is_some()
    }

    pub(crate) fn resumes_outer_text_at(&self, byte: usize) -> bool {
        self.edges_at(byte).next().is_some() && !self.opens_inline_at(byte)
    }

    pub(crate) fn same_text_item(&self, left: usize, right: usize) -> bool {
        engine_k::te_flow_same_run(&self.edge_keys(), self.byte(left) as u32, self.byte(right) as u32,
                                    self.style(left) as u32, self.style(right) as u32).unwrap()
    }
}
