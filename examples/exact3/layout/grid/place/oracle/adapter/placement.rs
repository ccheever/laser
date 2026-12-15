#[cfg(exact_core_no_std)]
#[allow(unused_imports)]
use crate::no_std_prelude::*;
use crate::*;
use alloc::collections::BTreeMap;
use gd_place as k;

pub const MAX_GRID_TRACKS: usize = 4096;
pub(crate) fn track_limit_for(maximum: usize) -> LayoutRefusal {
    LayoutRefusal::GridTrackLimit { maximum }
}
pub(crate) fn track_limit() -> LayoutRefusal {
    track_limit_for(MAX_GRID_TRACKS)
}

#[derive(Clone, Copy)]
pub(crate) struct Item {
    pub node: NodeKey,
    #[cfg(test)]
    definite: [Option<i64>; 2],
    start: [i64; 2],
    span: [i64; 2],
}

impl Item {
    pub fn range(self, axis: usize, first: i64) -> core::ops::Range<usize> {
        let v = k::gd_item_range(self.start[axis], self.span[axis], first).unwrap();
        v.start as usize..v.end as usize
    }
}

fn line_wire(line: GridLine) -> (u32, i64) {
    match line {
        GridLine::Auto => (0, 0),
        GridLine::Line(n) => (1, n.into()),
        GridLine::Span(n) => (2, n.into()),
    }
}

pub(crate) struct Placement {
    pub items: Vec<Item>,
    pub out_of_flow: Vec<NodeKey>,
    pub first: [i64; 2],
    pub end: [i64; 2],
    pub coverage: [Option<BTreeMap<i64, i64>>; 2],
    children: BoxChildren,
    explicit: [i64; 2],
    max_tracks: usize,
    gather: bool,
    occupied: Occupancy,
    #[cfg(test)]
    minor: usize,
    #[cfg(test)]
    group: usize,
}

impl Placement {
    pub fn new(
        explicit: [usize; 2],
        flow: GridAutoFlow,
        children: BoxChildren,
        _capacity: usize,
        track_limit_override: Option<u32>,
    ) -> Result<Self, LayoutRefusal> {
        let max_tracks = track_limit_override.map_or(MAX_GRID_TRACKS, |x| x as usize);
        let explicit = explicit.map(|n| i64::try_from(n).unwrap_or(i64::MAX));
        let mut occupied = Occupancy::default();
        let column = flow.axis == GridFlowAxis::Column;
        match occupied
            .session
            .as_mut()
            .unwrap()
            .get_mut()
            .init(
                0,
                explicit[0],
                explicit[1],
                max_tracks as u32,
                column,
                flow.packing == GridPacking::Dense,
            )
            .unwrap()
        {
            0 => {}
            2 => return Err(track_limit_for(max_tracks)),
            _ => panic!("unpublished placement allocation failed"),
        }
        Ok(Self {
            items: Vec::new(),
            out_of_flow: Vec::new(),
            first: [0; 2],
            end: explicit,
            coverage: Default::default(),
            children,
            explicit,
            max_tracks,
            gather: true,
            occupied,
            #[cfg(test)]
            minor: column as usize,
            #[cfg(test)]
            group: 0,
        })
    }

    pub fn retire(&mut self, arena: &FragmentArena) {
        let Some(mut session) = self.occupied.session.take() else {
            return;
        };
        let mut sizes = [0; 5];
        assert!(session.get_mut().retire(0, &mut sizes).unwrap());
        if sizes != [0; 5] {
            let session = alloc::rc::Rc::new(session);
            for (which, count) in sizes.into_iter().enumerate() {
                let owner = session.clone();
                arena.retire_values((0..count).map(move |_| {
                    assert!(owner.borrow_mut().release(0, which as u32).unwrap());
                }));
            }
        }
        for map in self.coverage.iter_mut().filter_map(Option::take) {
            arena.retire_values(map);
        }
    }

    pub fn positioned_lines(&self, axis: usize, [start, end]: [GridLine; 2]) -> [Option<i64>; 2] {
        let (a, x) = line_wire(start);
        let (b, y) = line_wire(end);
        let mut dst = [0; 2];
        let mask = k::gd_absolute_edges(
            self.explicit[axis],
            self.first[axis],
            self.end[axis],
            a,
            x,
            b,
            y,
            &mut dst,
        )
        .unwrap();
        core::array::from_fn(|i| (mask & (1 << i) != 0).then_some(dst[i] as i64))
    }

    pub fn step(&mut self, ctx: &StepContext<'_>) -> Result<bool, LayoutRefusal> {
        let mut data = [0; 13];
        if self.gather {
            match self.children.step(ctx.tree) {
                Some(None) => {}
                None => data[0] = 1,
                Some(Some(n)) => {
                    let s = ctx.tree.style(n);
                    let pos = match s.position {
                        Position::Absolute => 1,
                        Position::Fixed => 2,
                        _ => 0,
                    };
                    data[..5].copy_from_slice(&[
                        2,
                        n.index.into(),
                        n.generation.into(),
                        s.order as u64,
                        pos,
                    ]);
                    for (out, line) in data[5..]
                        .chunks_exact_mut(2)
                        .zip(s.grid_item.placement.into_iter().flatten())
                    {
                        let (tag, value) = line_wire(line);
                        out.copy_from_slice(&[tag.into(), value as u64]);
                    }
                }
            }
        }
        let coverage =
            u32::from(self.coverage[0].is_some()) + 2 * u32::from(self.coverage[1].is_some());
        let session = self.occupied.session.as_mut().unwrap().get_mut();
        let mut dst = [0; 8];
        let status = session.advance(0, &data, coverage, &mut dst).unwrap();
        self.gather = dst[0] == 0;
        self.first = [dst[1] as i64, dst[2] as i64];
        self.end = [dst[3] as i64, dst[4] as i64];
        match status {
            0 => return Ok(false),
            1 => {}
            2 => return Err(track_limit_for(self.max_tracks)),
            _ => panic!("unpublished placement allocation failed"),
        }
        // Transfer completed results once into the types the Rust frame borrows.
        if self.items.is_empty() && self.out_of_flow.is_empty() {
            self.items.reserve(dst[5] as usize);
            self.out_of_flow.reserve(dst[6] as usize);
            let mut out = [0; 7];
            for index in 0..dst[5] as u32 {
                assert!(session.item(0, index, &mut out).unwrap());
                self.items.push(Item {
                    node: NodeKey {
                        index: out[0] as u32,
                        generation: out[1] as u32,
                    },
                    start: [out[2] as i64, out[3] as i64],
                    span: [out[4] as i64, out[5] as i64],
                    #[cfg(test)]
                    definite: core::array::from_fn(|i| {
                        (out[6] & (1 << i) != 0).then_some(out[2 + i] as i64)
                    }),
                });
            }
            for index in 0..dst[6] as u32 {
                assert!(session.positioned(0, index, &mut out).unwrap());
                self.out_of_flow.push(NodeKey {
                    index: out[0] as u32,
                    generation: out[1] as u32,
                });
            }
            for index in 0..dst[7] as u32 {
                if session.delta(0, index, &mut out).unwrap() {
                    self.coverage[out[0] as usize]
                        .as_mut()
                        .unwrap()
                        .insert(out[1] as i64, out[2] as i64);
                }
            }
        }
        Ok(true)
    }
}
