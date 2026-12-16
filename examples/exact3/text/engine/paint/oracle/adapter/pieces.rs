use engine_k as k;
#[derive(Default)]
pub(super) struct Pieces {
    state: k::TePaintPieces,
    members: Vec<k::TePaintPiece>,
    parts: Vec<k::TePaintFragment>,
    runs: Vec<k::TePaintRun>,
    atoms: Vec<k::TePlacedAtomic>,
}
fn edge(e: InlineEdge) -> k::TeInlineEdge {
    k::TeInlineEdge {
        decoration: e.decoration.raw(),
        margin: e.margin.raw(),
    }
}
fn node(p: &k::TePaintPiece) -> NodeKey {
    NodeKey {
        index: p.info.node,
        generation: p.info.generation,
    }
}
fn leaf_id(leaf: Option<Leaf>) -> k::TeLeaf {
    let (tag, index, detail) = match leaf {
        Some(Leaf::Text(i)) => (0, i as u32, 0),
        Some(Leaf::Hyphen) => (1, 0, 0),
        Some(Leaf::Tab(i)) => (2, i as u32, 0),
        Some(Leaf::Box(i, part)) => (3, i as u32, part as u32),
        Some(Leaf::Atomic(a)) => (4, a.index, a.generation),
        None => (u32::MAX, 0, 0),
    };
    k::TeLeaf { tag, index, detail }
}
impl Pieces {
    pub(super) fn retire(&mut self, arena: &exact_layout::FragmentArena) {
        arena.retire_list(core::mem::take(&mut self.members));
    }
    fn index(&self, id: usize) -> usize {
        k::te_piece_find(&self.members, id as u32).unwrap() as usize
    }
    pub(super) fn observe(
        &mut self,
        p: PreparedRef<'_>,
        index: usize,
        cell: usize,
        line: Range<usize>,
        content: bool,
    ) {
        let b = &p.itemization.boxes[index];
        let [l, r] = b.boundaries;
        let info = k::TePaintBox {
            id: index as u32,
            node: b.node.index,
            generation: b.node.generation,
            style: b.style as u32,
            start: b.cells.start as u32,
            end: b.cells.end as u32,
            flags: l as u32
                | (r as u32) << 1
                | ((b.direction == Direction::Rtl) as u32) << 2
                | (b.culled as u32) << 3,
            left: edge(b.edges[0]),
            right: edge(b.edges[1]),
        };
        for attempt in 0..2 {
            if k::te_piece_observe(
                &mut self.state,
                &mut self.members,
                &info,
                cell as u32,
                line.start as u32,
                line.end as u32,
                p.flow.cells[cell].ch() as u32,
                content,
                p.settings.applies(PlaceRule::CollapsedBox),
            )
            .unwrap()
            {
                return;
            }
            assert_eq!(attempt, 0);
            self.members.push(Default::default());
        }
    }
    pub(super) fn attachment(&self, i: usize) -> Option<[(usize, f64); 2]> {
        let mut edges = [0.; 2];
        if !k::te_piece_attachment(&self.members, i as u32, &mut edges).unwrap() {
            return None;
        }
        let p = &self.members[i];
        Some([(p.first as usize, edges[0]), (p.last as usize, edges[1])])
    }
    pub(super) fn sets_baseline(&self, index: usize, cell: usize) -> bool {
        k::te_piece_sets(&self.members[self.index(index)], cell as u32).unwrap()
    }
    pub(super) fn place(
        &mut self,
        index: usize,
        cell: usize,
        baseline: Option<LayoutUnit>,
        interval: &mut [f64; 2],
    ) {
        let i = self.index(index);
        assert!(k::te_piece_interval(
            &mut self.members[i],
            cell as u32,
            baseline.unwrap_or_default().raw(),
            interval
        )
        .unwrap());
    }
    pub(super) fn fragment(
        &mut self,
        index: usize,
        cell: usize,
        visual: usize,
        [before, after]: [bool; 2],
        [l, r]: [f64; 2],
    ) {
        let i = self.index(index);
        for attempt in 0..2 {
            if k::te_piece_split(
                &mut self.state,
                &mut self.members[i],
                &mut self.parts,
                cell as u32,
                visual as u32,
                before,
                after,
                l,
                r,
            )
            .unwrap()
            {
                return;
            }
            assert_eq!(attempt, 0);
            self.parts.push(Default::default());
        }
    }
    pub(super) fn descendant(&self, index: usize) -> Leaf {
        let d = k::te_piece_descendant(&self.members[self.index(index)]).unwrap();
        Leaf::Box(d.index as usize, d.detail as usize)
    }
    pub(super) fn leaf(
        &mut self,
        index: usize,
        leaf: Option<Leaf>,
        item: usize,
        level: Option<u8>,
        [l, r]: [f64; 2],
        visual: usize,
        baseline: LayoutUnit,
        style: usize,
    ) {
        let i = self.index(index);
        for attempt in 0..2 {
            if k::te_piece_leaf(
                &mut self.state,
                &mut self.members[i],
                &mut self.runs,
                leaf_id(leaf),
                item as u32,
                level.map_or(256, u32::from),
                l,
                r,
                visual as u32,
                baseline.raw(),
                style as u32,
            )
            .unwrap()
            {
                return;
            }
            assert_eq!(attempt, 0);
            self.runs.push(Default::default());
        }
    }
    pub(super) fn next(
        &mut self,
        _: &[InlineBox],
        atomics: &[PlacedAtomic],
    ) -> Option<PlacedInline> {
        if self.atoms.len() != atomics.len() {
            self.atoms = atomics
                .iter()
                .map(|a| k::TePlacedAtomic {
                    node_index: a.node.index,
                    node_generation: a.node.generation,
                    source_start: a.source.start as u32,
                    source_end: a.source.end as u32,
                    inline_pos: a.inline.raw(),
                    top: a.top.raw(),
                    height: a.size.height.raw(),
                    width: a.size.width.raw(),
                })
                .collect();
        }
        let mut dst = [k::TePlacedInline::default()];
        match k::te_pieces_step(
            &mut self.state,
            &self.members,
            &self.parts,
            &mut self.runs,
            &self.atoms,
            &mut dst,
        )
        .unwrap()
        {
            0 => return None,
            1 => (),
            _ => unreachable!(),
        }
        let [v] = dst;
        Some(PlacedInline {
            node: NodeKey {
                index: v.node_index,
                generation: v.node_generation,
            },
            style: v.style as usize,
            inline: LayoutUnit::from_raw(v.inline_pos),
            width: LayoutUnit::from_raw(v.width),
            baseline: LayoutUnit::from_raw(v.baseline),
            edges: [v.edges & 1 != 0, v.edges & 2 != 0],
            extent_of: self.members.get(v.extent_of as usize).map(node),
            atomic: atomics
                .get(v.atomic as usize)
                .map(|a| [a.top, a.size.height]),
        })
    }
}
