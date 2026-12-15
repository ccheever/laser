use super::*;
use exact_game_render_core::{BoundId, Record};
use g3_native as k;

struct Culling {
    state: k::G3ShapeOrder,
    table: Vec<u32>,
    handles: Vec<BoundId>,
}

impl ShapeOrder for Culling {
    fn install(&mut self, r: &mut Registrar<'_>, shapes: &[(Shape, Held)], sockets: bool) {
        self.state =
            k::g3_culling_install(self.state.cell, sockets, 0, self.state.bound_count).unwrap();
        for step in 0.. {
            let q =
                k::g3_culling_register(self.state, step, shapes.len().try_into().unwrap()).unwrap();
            match q.op {
                0 => break,
                1 => {
                    r.spatial_cull(f32::from_bits(q.target));
                    self.handles.reserve(q.count as usize);
                    self.table.resize(self.table.len() + q.count as usize, 0);
                }
                2 => {
                    let bounds = shapes[q.target as usize].1.bounds;
                    let id = r.bound(bounds.0, bounds.1);
                    let slot = self.handles.len() as u32;
                    self.handles.push(id);
                    self.state =
                        k::g3_culling_accept(self.state, q.first, slot, &mut self.table).unwrap();
                }
                _ => unreachable!(),
            }
        }
    }
    fn models(&self, s: &mut models::State, r: &mut Registrar<'_>) {
        if k::g3_culling_models(self.state).unwrap() {
            models::register_bounds(s, r);
        }
    }
    fn put(
        &self,
        out: &mut Records<'_>,
        at: (&Owner, u32),
        shape: u32,
        pose: Pose,
        draw: Draw,
        old: Option<Record>,
    ) {
        let q = k::g3_culling_put(self.state, &self.table, at.1, shape, draw.sort).unwrap();
        let bound = match q.op {
            1 => Some(self.handles[q.target as usize]),
            2 => None,
            _ => panic!("shape index out of bounds"),
        };
        put(out, at, bound, pose, draw, old);
    }
}
pub(super) fn put(
    out: &mut Records<'_>,
    (owner, part): (&Owner, u32),
    bound: Option<BoundId>,
    pose: Pose,
    mut draw: Draw,
    old: Option<Record>,
) {
    let spatial = bound
        .map(|id| out.spatial_key(id, pose, draw.sort))
        .unwrap_or_default();
    let (prior, words, previous, payload) = shape_order::loans(old, draw.payload);
    let q = k::g3_culling_commit(
        bound.is_some(),
        spatial,
        draw.sort,
        old.is_some(),
        prior,
        words,
        shape_order::pack(draw.words),
        previous,
        payload,
    )
    .unwrap();
    match q.op {
        0 => (),
        1 | 2 => {
            draw.sort = q.offset;
            out.set(owner, part, draw);
            out.bound_part(owner, part, if q.op == 1 { bound } else { None });
        }
        _ => unreachable!(),
    }
}
impl<M: models::Mode> Solids<M> {
    pub fn cull(&mut self) {
        self.order_from(k::g3_cull(self.drawn.is_some()).unwrap());
    }
    pub fn cull_cell(&mut self, metres: f32) {
        self.order_from(k::g3_cull_cell(self.drawn.is_some(), metres.to_bits()).unwrap());
    }
    fn order_from(&mut self, answer: k::G3Progress) {
        match answer.status {
            0 => {
                self.shape_order = Box::new(Culling {
                    state: k::g3_culling_install(answer.detail, false, 0, 0).unwrap(),
                    table: vec![],
                    handles: vec![],
                })
            }
            1 => panic!("enable culling before registration"),
            2 => panic!("give a positive finite cell width"),
            _ => unreachable!(),
        }
    }
}
