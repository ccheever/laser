use super::paint::{paint_index, te_ink};
use engine_k as k;
pub(super) type Leaf = k::TeLeaf;
type Map = te_ink::host::Session;
fn map() -> Map {
    let mut m = Map::new(1).unwrap();
    m.create(0).unwrap();
    m
}
#[derive(Default)]
pub(super) struct Pieces {
    state: k::TePaintPieces,
    members: Vec<k::TePaintPiece>,
    parts: Vec<k::TePaintFragment>,
    runs: Vec<k::TePaintRun>,
    keys: Option<Map>,
    seen: Vec<Option<Map>>,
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
impl Pieces {
    pub(super) fn retire(&mut self, arena: &exact_layout::FragmentArena) {
        arena.retire_list(core::mem::take(&mut self.members));
    }
    fn index(&mut self, id: usize) -> usize {
        self.keys
            .as_mut()
            .unwrap()
            .key(0, paint_index(id), 0, 0)
            .unwrap() as usize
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
            id: paint_index(index),
            node: b.node.index,
            generation: b.node.generation,
            style: paint_index(b.style),
            start: paint_index(b.cells.start),
            end: paint_index(b.cells.end),
            flags: l as u32
                | (r as u32) << 1
                | ((b.direction == Direction::Rtl) as u32) << 2
                | (b.culled as u32) << 3,
            left: edge(b.edges[0]),
            right: edge(b.edges[1]),
        };
        let member = self
            .keys
            .get_or_insert_with(map)
            .key(0, paint_index(index), 0, 1)
            .unwrap();
        assert!(member <= self.state.count);
        if member == self.state.count {
            self.members.push(Default::default());
            self.seen.push(None);
        }
        assert!(k::te_piece_observe(
            member,
            &mut self.state,
            &mut self.members,
            &info,
            paint_index(cell),
            paint_index(line.start),
            paint_index(line.end),
            p.flow.cells[cell].ch() as u32,
            content,
            p.settings.applies(PlaceRule::CollapsedBox),
        )
        .unwrap());
    }
    pub(super) fn attachment(&self, i: usize) -> Option<[(usize, f64); 2]> {
        let mut edges = [0.; 2];
        if !k::te_piece_attachment(&self.members, paint_index(i), &mut edges).unwrap() {
            return None;
        }
        let p = &self.members[i];
        Some([(p.first as usize, edges[0]), (p.last as usize, edges[1])])
    }
    pub(super) fn sets_baseline(&mut self, index: usize, cell: usize) -> bool {
        let i = self.index(index);
        k::te_piece_sets(&self.members[i], paint_index(cell)).unwrap()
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
            paint_index(cell),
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
                paint_index(cell),
                paint_index(visual),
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
    pub(super) fn descendant(&mut self, index: usize) -> Leaf {
        let i = self.index(index);
        k::te_piece_descendant(&self.members[i], paint_index(i)).unwrap()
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
        let mut key = leaf.unwrap_or(Leaf {
            tag: u32::MAX,
            ..Default::default()
        });
        if key.tag == 3 {
            match self.seen[i]
                .get_or_insert_with(map)
                .key(0, key.index, key.detail, 2)
                .unwrap()
            {
                0 => key.tag = u32::MAX,
                1 => (),
                _ => panic!("piece key refused"),
            }
        }
        for attempt in 0..2 {
            if k::te_piece_leaf(
                cfg!(target_arch = "aarch64"),
                &mut self.state,
                &mut self.members[i],
                &mut self.runs,
                key,
                paint_index(item),
                level.map_or(256, u32::from),
                l,
                r,
                paint_index(visual),
                baseline.raw(),
                paint_index(style),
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
        atomics: &[k::TePlacedAtomic],
    ) -> Option<PlacedInline> {
        let mut dst = [k::TePlacedInline::default()];
        match k::te_pieces_step(
            &mut self.state,
            &self.members,
            &self.parts,
            &mut self.runs,
            atomics,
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
                .map(|a| [LayoutUnit::from_raw(a.top), LayoutUnit::from_raw(a.height)]),
        })
    }
}
