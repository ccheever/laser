// The unmodified modules choose every callback. The stand-ins record
// those calls without linking a second renderer or borrowing its arena.
#![allow(dead_code)]
extern crate self as exact_game_render_core;
use std::{cell::Cell, marker::PhantomData};
mod culling;
mod panes;
mod shape_order;
mod text;
use shape_order::ShapeOrder;
include!("part.rs");
mod producer {
    pub(crate) use crate::{models, Solids};
}
pub(crate) mod models {
    pub trait Mode {}
    pub trait Moving: Mode {}
    impl Mode for () {}
    pub struct Animated;
    impl Mode for Animated {}
    impl Moving for Animated {}
    #[derive(Default)]
    pub struct State(pub u32);
    pub fn register_bounds(s: &mut State, _: &mut crate::Registrar<'_>) {
        s.0 += 1;
    }
}
pub(crate) struct Solids<M: models::Mode> {
    drawn: Option<()>,
    shape_order: Box<dyn ShapeOrder>,
    sun: bool,
    ty: PhantomData<M>,
}
impl<M: models::Mode> Solids<M> {
    fn new(sun: bool) -> Self {
        Self {
            drawn: None,
            shape_order: Box::new(()),
            sun,
            ty: PhantomData,
        }
    }
    fn shadowed(&self) -> Option<((), Parts)> {
        self.sun.then_some((
            (),
            Parts {
                read: |mut p, _| {
                    p.flags |= 8;
                    p
                },
            },
        ))
    }
    fn colour(&self, kind: usize, entry: &'static str) -> Pipeline {
        Pipeline {
            kind: kind as u32,
            entry,
            flags: 0,
        }
    }
}
#[derive(Clone,Copy)]
struct Parts {
    read: fn(Pipeline, &()) -> Pipeline,
}
pub enum Blend {
    Alpha,
}
pub struct Pipeline {
    kind: u32,
    entry: &'static str,
    flags: u32,
}
impl Pipeline {
    fn blend(mut self, _: Blend) -> Self {
        self.flags |= 1;
        self
    }
    fn depth_write(mut self, depth: bool) -> Self {
        if !depth {
            self.flags |= 2;
        }
        self
    }
    fn back_to_front(mut self) -> Self {
        self.flags |= 4;
        self
    }
}
pub type PipelineId = u32;
pub type BoundId = u32;
type Shape = ();
struct Held {
    bounds: (u32, u32),
}
type Pose = u32;
type Owner = ();
#[derive(Clone, Copy)]
pub struct Record {
    sort: u64,
    words: [u32; 2],
    payload: Option<u32>,
}
type Draw = Record;
#[derive(Default)]
pub struct Registrar<'a> {
    grid: u32,
    bounds: Vec<(u32, u32)>,
    steps: Vec<[u32; 3]>,
    ty: PhantomData<&'a ()>,
}
impl Registrar<'_> {
    fn spatial_cull(&mut self, cell: f32) {
        self.grid = cell.to_bits();
    }
    fn bound(&mut self, a: u32, b: u32) -> u32 {
        self.bounds.push((a, b));
        500 + self.bounds.len() as u32
    }
    fn back_to_front(&mut self) {
        self.steps.push([0, 0, 0]);
    }
    fn pipeline(&mut self, p: Pipeline) -> PipelineId {
        let sun = match p.entry {
            "lit_blended" => 0,
            "lit_blended_sun" => 1,
            _ => panic!(),
        };
        self.steps.push([p.kind, sun, p.flags]);
        self.steps.len() as u32
    }
}
struct Records<'a> {
    called: Cell<u32>,
    writes: Vec<u32>,
    last: u64,
    bound: Option<u32>,
    ty: PhantomData<&'a ()>,
}
impl Records<'_> {
    fn spatial_key(&self, id: u32, pose: u32, sort: u64) -> u64 {
        assert_eq!(self.called.replace(id), 0);
        (sort & 0xffffffff00000000) | u64::from(pose ^ id)
    }
    fn set(&mut self, _: &Owner, _: u32, d: Draw) {
        self.writes.push(1);
        self.last = d.sort;
    }
    fn bound_part(&mut self, _: &Owner, _: u32, b: Option<u32>) {
        self.writes.push(2);
        self.bound = b;
    }
}
fn save(name: &str, data: Vec<u32>) {
    std::fs::write(
        name,
        data.into_iter()
            .flat_map(u32::to_le_bytes)
            .collect::<Vec<_>>(),
    )
    .unwrap();
}
fn pane<M: models::Mode>(api: &panes::Panes<M>, sun: bool, begin: usize) -> (String, Vec<u32>) {
    let s = Solids::new(sun);
    let mut text = String::new();
    (api.text)(&mut text, sun);
    let mut r = Registrar::default();
    let mut ids = vec![0; begin];
    let mut at = [[u32::MAX as usize; 3]; 2];
    (api.declare)(&s, &mut r, &mut ids, &mut at);
    let mut row = vec![
        sun as u32,
        begin as u32,
        ids.len() as u32,
        at[0][2] as u32,
        at[1][2] as u32,
        r.steps.len() as u32,
    ];
    row.extend(r.steps.into_iter().flatten());
    row.resize(21, 0);
    (text, row)
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut cells = vec![];
    for registered in [false, true] {
        for value in [
            0,
            0x80000000,
            1.0f32.to_bits(),
            (-1.0f32).to_bits(),
            0x7fc00000,
            0x7f800000,
            0xff800000,
            1,
            0x7f7fffff,
            0x41800000,
        ] {
            let r = std::panic::catch_unwind(|| {
                let mut s = Solids::<()>::new(false);
                if registered {
                    s.drawn = Some(());
                }
                s.cull_cell(f32::from_bits(value));
            });
            let code = match r {
                Ok(()) => 0,
                Err(e) => {
                    let t = e
                        .downcast_ref::<&str>()
                        .copied()
                        .or_else(|| e.downcast_ref::<String>().map(String::as_str))
                        .unwrap();
                    match t {
                        "enable culling before registration" => 1,
                        "give a positive finite cell width" => 2,
                        _ => panic!(),
                    }
                }
            };
            cells.extend([registered as u32, value, code]);
        }
    }
    save("cells.bin", cells);
    let shapes = (0..4)
        .map(|i| {
            (
                (),
                Held {
                    bounds: (10 + i, 20 + i),
                },
            )
        })
        .collect::<Vec<_>>();
    let mut rows = vec![];
    for mode in 0..3 {
        for sockets in [false, true] {
            let mut s = Solids::<()>::new(false);
            if mode == 1 {
                s.cull();
            }
            if mode == 2 {
                s.cull_cell(0.125);
            }
            let mut r = Registrar::default();
            s.shape_order.install(&mut r, &shapes, sockets);
            let mut state = models::State::default();
            s.shape_order.models(&mut state, &mut r);
            for (i, &pair) in r.bounds.iter().enumerate() {
                assert_eq!(pair, shapes[i].1.bounds);
            }
            for part in [0, STAND_PART, STAND_PART + 1] {
                for shape in 0..4 {
                    let pose = 42 + shape;
                    for edit in 0..8 {
                        let sort = 0x12345678fef0aced;
                        let draw = Record {
                            sort,
                            words: [3, 7],
                            payload: Some(11),
                        };
                        let mut out = Records {
                            called: Cell::new(0),
                            writes: vec![],
                            last: 0,
                            bound: None,
                            ty: PhantomData,
                        };
                        s.shape_order
                            .put(&mut out, (&(), part), shape, pose, draw, None);
                        let key = out.last;
                        out.called.set(0);
                        out.writes.clear();
                        out.last = 0;
                        out.bound = None;
                        let mut prior = Record { sort: key, ..draw };
                        match edit {
                            2 => prior.sort ^= 1,
                            3 => prior.sort ^= 1 << 56,
                            4 => prior.words[0] = 1,
                            5 => prior.words[1] = 8,
                            6 => prior.payload = None,
                            7 => prior.payload = Some(12),
                            _ => (),
                        }
                        let old = (edit != 0).then_some(prior);
                        s.shape_order
                            .put(&mut out, (&(), part), shape, pose, draw, old);
                        assert!(matches!(out.writes.as_slice(), [] | [1] | [1, 2]));
                        rows.extend([
                            mode,
                            sockets as u32,
                            r.grid,
                            r.bounds.len() as u32,
                            state.0,
                            part,
                            shape,
                            pose,
                            sort as u32,
                            (sort >> 32) as u32,
                            prior.sort as u32,
                            (prior.sort >> 32) as u32,
                            prior.words[0],
                            prior.words[1],
                            prior.payload.unwrap_or(0),
                            old.is_some() as u32,
                            out.called.get(),
                            out.writes.len() as u32,
                            out.last as u32,
                            (out.last >> 32) as u32,
                            out.bound.unwrap_or(0),
                        ]);
                    }
                }
            }
        }
    }
    save("placements.bin", rows);
    let mut stages = vec![];
    for sun in [false, true] {
        for begin in [0, 5, 103] {
            let p = pane(&panes::PANES, sun, begin);
            assert_eq!(
                p,
                pane(&panes::Panes::<models::Animated>::VALUE, sun, begin)
            );
            std::fs::write(if sun { "shadowed.bin" } else { "plain.bin" }, p.0).unwrap();
            stages.extend(p.1);
        }
    }
    save("pipelines.bin", stages);
}
