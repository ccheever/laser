use crate::*;
use alloc::rc::Rc;
use core::cell::RefCell;
use gd_place::{self as k, host::Session};

pub const MAX_GRID_TRACKS: usize = 4096;
pub(crate) fn track_limit() -> LayoutRefusal {
    LayoutRefusal::GridTrackLimit {
        maximum: k::gd_place_maximum().unwrap() as usize,
    }
}

type Owner = Rc<RefCell<Session>>;

#[derive(Clone, Copy)]
pub(crate) struct Item {
    pub node: NodeKey,
    definite: [Option<i64>; 2],
    start: [i64; 2],
    span: [i64; 2],
}
impl Item {
    fn read(s: &mut Session, i: u32) -> Self {
        let mut v = [0; 9];
        assert!(s.item(0, i, &mut v).unwrap());
        Self {
            node: NodeKey {
                index: v[0] as u32,
                generation: v[1] as u32,
            },
            definite: [
                (v[2] & 1 != 0).then_some(v[3] as i64),
                (v[2] & 2 != 0).then_some(v[4] as i64),
            ],
            start: [v[5] as i64, v[6] as i64],
            span: [v[7] as i64, v[8] as i64],
        }
    }
    fn value(self) -> k::GdItem {
        k::GdItem {
            node_index: self.node.index,
            node_generation: self.node.generation,
            definite: self.definite[0].is_some() as u8 | ((self.definite[1].is_some() as u8) << 1),
            definite_inline: self.definite[0].unwrap_or_default(),
            definite_block: self.definite[1].unwrap_or_default(),
            start_inline: self.start[0],
            start_block: self.start[1],
            span_inline: self.span[0],
            span_block: self.span[1],
        }
    }
    pub fn range(self, axis: usize, first: i64) -> core::ops::Range<usize> {
        let r = k::gd_item_range(&self.value(), axis as u32, first).unwrap();
        r.start as usize..r.end as usize
    }
}

fn edge(v: GridLine) -> (u32, i64) {
    match v {
        GridLine::Auto => (0, 0),
        GridLine::Line(x) => (1, x as i64),
        GridLine::Span(n) => (2, n as i64),
    }
}

pub(crate) struct Coverage(Owner, u32);
impl Coverage {
    pub fn read(&self, line: i64) -> i64 {
        self.0.borrow_mut().coverage(0, self.1, line).unwrap()
    }
}

struct Occupancy(Owner);
pub(crate) struct Placement {
    pub items: Vec<Item>,
    pub out_of_flow: Vec<NodeKey>,
    pub first: [i64; 2],
    pub end: [i64; 2],
    pub coverage: [Option<Coverage>; 2],
    explicit: [usize; 2],
    children: BoxChildren,
    occupied: Occupancy,
    #[cfg(test)]
    group: u32,
}

impl Placement {
    pub fn coverage_view(&self, axis: usize) -> Coverage {
        Coverage(self.occupied.0.clone(), axis as u32)
    }
    pub fn new(
        explicit: [usize; 2],
        flow: GridAutoFlow,
        children: BoxChildren,
        capacity: usize,
        limit: Option<u32>,
    ) -> Result<Self, LayoutRefusal> {
        let mut s = Session::new(1).unwrap();
        s.create(0).unwrap();
        let mut detail = [0];
        let status = s
            .begin(
                0,
                explicit[0].try_into().unwrap(),
                explicit[1].try_into().unwrap(),
                flow.axis == GridFlowAxis::Column,
                flow.packing == GridPacking::Dense,
                limit.is_some(),
                limit.unwrap_or_default(),
                1,
                &mut detail,
            )
            .unwrap();
        let mut v = [0; 7];
        if status == 2 {
            return Err(LayoutRefusal::GridTrackLimit {
                maximum: detail[0] as usize,
            });
        }
        assert_eq!(status, 0);
        assert!(s.view(0, &mut v).unwrap());
        Ok(Self {
            items: Vec::with_capacity(capacity),
            out_of_flow: Vec::new(),
            coverage: [None, None],
            first: [v[0] as i64, v[1] as i64],
            end: [v[2] as i64, v[3] as i64],
            explicit,
            children,
            occupied: Occupancy(Rc::new(RefCell::new(s))),
            #[cfg(test)]
            group: 0,
        })
    }

    pub fn positioned_lines(&self, axis: usize, [start, end]: [GridLine; 2]) -> [Option<i64>; 2] {
        let (a, x) = edge(start);
        let (b, y) = edge(end);
        let mut v = [0; 2];
        let flags = k::gd_absolute_edges(
            self.explicit[axis] as i64,
            self.first[axis],
            self.end[axis],
            a,
            x,
            b,
            y,
            &mut v,
        )
        .unwrap();
        [
            (flags & 1 != 0).then_some(v[0] as i64),
            (flags & 2 != 0).then_some(v[1] as i64),
        ]
    }

    pub fn step(&mut self, ctx: &StepContext<'_>) -> Result<bool, LayoutRefusal> {
        let mut s = self.occupied.0.borrow_mut();
        let mut key = NodeKey::default();
        let mut order = 0;
        let mut pos = 0;
        let mut lines = [[GridLine::Auto; 2]; 2];
        let mut event = 0;
        if s.phase(0).unwrap() == 0 {
            match self.children.step(ctx.tree) {
                Some(Some(node)) => {
                    key = node;
                    let style = ctx.tree.style(node);
                    pos = style.position as u32;
                    order = style.order;
                    lines = style.grid_item.placement;
                    event = 2;
                }
                Some(None) => {}
                None => event = 1,
            }
        }
        let [[(a, x), (b, y)], [(c, z), (d, w)]] = lines.map(|pair| pair.map(edge));
        let mask = self.coverage[0].is_some() as u32 | ((self.coverage[1].is_some() as u32) << 1);
        let mut change = [0];
        let status = s
            .step(
                0,
                1,
                event,
                key.index,
                key.generation,
                pos,
                order,
                a,
                x,
                b,
                y,
                c,
                z,
                d,
                w,
                mask,
                &mut change,
            )
            .unwrap();
        let mut v = [0; 7];
        assert!(s.view(0, &mut v).unwrap());
        self.first = [v[0] as i64, v[1] as i64];
        self.end = [v[2] as i64, v[3] as i64];
        self.items.truncate(v[4] as usize);
        if change[0] != u32::MAX {
            let item = Item::read(&mut s, change[0]);
            let i = change[0] as usize;
            if i == self.items.len() {
                self.items.push(item);
            } else {
                self.items[i] = item;
            }
        }
        if self.out_of_flow.len() < v[5] as usize {
            let id = s.key(0, self.out_of_flow.len() as u32).unwrap();
            self.out_of_flow.push(NodeKey {
                index: id as u32,
                generation: (id >> 32) as u32,
            });
        }
        match status {
            0 => Ok(false),
            1 => Ok(true),
            2 => Err(LayoutRefusal::GridTrackLimit {
                maximum: v[6] as usize,
            }),
            _ => panic!("placement owner status {status}"),
        }
    }

    pub fn retire(&mut self, arena: &FragmentArena) {
        let mut sizes = [0; 6];
        if !self
            .occupied
            .0
            .borrow_mut()
            .retire(0, 1, &mut sizes)
            .unwrap()
        {
            return;
        }
        self.coverage = [None, None];
        for (i, n) in sizes.into_iter().enumerate() {
            let owner = self.occupied.0.clone();
            arena.retire_values((0..n).map(move |_| {
                assert!(owner.borrow_mut().release(0, i as u32).unwrap());
            }));
        }
    }
}

#[cfg(test)]
impl Occupancy {
    fn set(&mut self, [x, y]: [i64; 2]) {
        assert!(self.0.borrow_mut().occupy(0, x, y).unwrap());
    }
}
#[cfg(test)]
struct Candidate {
    start: [i64; 2],
    cell: [i64; 2],
}
#[cfg(test)]
impl Candidate {
    fn new(start: [i64; 2]) -> Self {
        Self { start, cell: start }
    }
}
#[cfg(test)]
enum Phase {
    Probe(Candidate),
    Mark,
}
#[cfg(test)]
impl Placement {
    fn probe(&self, c: Candidate, item: Item) -> Result<Phase, LayoutRefusal> {
        let mut v = [0; 4];
        let status = self
            .occupied
            .0
            .borrow_mut()
            .probe(
                0,
                self.group,
                c.start[0],
                c.start[1],
                c.cell[0],
                c.cell[1],
                item.value().definite as u32,
                item.span[0],
                item.span[1],
                &mut v,
            )
            .unwrap();
        match status {
            3 => Ok(Phase::Probe(Candidate {
                start: [v[0] as i64, v[1] as i64],
                cell: [v[2] as i64, v[3] as i64],
            })),
            4 => Ok(Phase::Mark),
            _ => Err(track_limit()),
        }
    }
}
