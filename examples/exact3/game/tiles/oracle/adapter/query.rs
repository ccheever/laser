use crate::{k, Layer};
use exact_game_collide::{Changes, Part, Placed, Source, Touch};
use exact_game_core::{
    math::{Vec2, Vec3},
    Entity,
};
use std::{any::Any, rc::Rc};
pub const HALF_DEPTH: f32 = 1024.;
pub fn crosses_top(down: bool, bottom: f64, top: f64) -> bool {
    k::gt_crosses_top(down, bottom, top).unwrap()
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TileHit {
    pub cell: [i32; 2],
    pub touch: Touch,
}
fn decode(s: &[i32]) -> TileHit {
    let f = |i: usize| f32::from_bits(s[i] as u32);
    let v = |i: usize| Vec3::new(f(i), f(i + 1), f(i + 2));
    TileHit {
        cell: [s[0], s[1]],
        touch: Touch::tile_touch(f(2), v(4), v(7), f(3), s[10] != 0),
    }
}
fn v(p: Vec2) -> Vec3 {
    Vec3::new(p.x, p.y, 0.)
}
impl Layer {
    fn run(
        &self,
        op: u32,
        shape: Option<&Placed>,
        p: Vec2,
        h: Vec2,
        m: Vec3,
        max: f32,
        mut send: impl FnMut(&[i32]),
    ) -> [i32; 67] {
        let mut state = [0; 67];
        let packed = shape.map(Placed::tile_words);
        let (words, seeds) = packed
            .as_ref()
            .map(|(r, s)| (r.as_slice(), *s))
            .unwrap_or((&[], 0));
        loop {
            match k::gt_query(
                self.rows(),
                words,
                seeds,
                op,
                p.x,
                p.y,
                h.x,
                h.y,
                m.x,
                m.y,
                m.z,
                max,
                &mut state,
            )
            .unwrap()
            {
                0 | 1 => return state,
                2 => send(&state),
                403 => {
                    if cfg!(any(
                        exact_delivery_refusals,
                        all(target_arch = "wasm32", not(debug_assertions))
                    )) {
                        panic!("E0403")
                    }
                    let why = match state[11] {
                        1 => exact_game_collide::Unplaced::Size(exact_game_collide::Shape::Box {
                            half: v(h),
                        }),
                        2 => exact_game_collide::Unplaced::Pose(exact_game_core::math::Pose {
                            translation: v(p),
                            ..exact_game_core::math::Pose::IDENTITY
                        }),
                        _ => unreachable!(),
                    };
                    panic!("E0403: {why}")
                }
                404 => panic!("E0404: keep swept bounds within 4194304 cells of the origin"),
                405 => panic!("tile query exceeds 65536 cells; shorten the query"),
                407 => panic!("tile motion must be finite; supply finite components"),
                code @ 308..=310 => Touch::tile_refusal(code, v(p), m, max),
                code => panic!("invalid K query {code}"),
            }
        }
    }
    pub fn overlap(&self, p: Vec2, h: Vec2) -> bool {
        self.run(0, None, p, h, Vec3::ZERO, 0., |_| {})[18] != 0
    }
    #[cfg(debug_assertions)]
    pub fn seed_overlap_fringe(&self, p: Vec2, h: Vec2) -> bool {
        self.run(6, None, p, h, Vec3::ZERO, 0., |_| {})[18] != 0
    }
    pub fn ray(&self, p: Vec2, d: Vec2, max: f32) -> Option<TileHit> {
        let s = self.run(1, None, p, Vec2::ZERO, v(d), max, |_| {});
        (s[18] != 0).then(|| decode(&s))
    }
    pub fn sweep_box(&self, p: Vec2, h: Vec2, m: Vec2) -> Option<TileHit> {
        let s = self.run(2, None, p, h, v(m), 0., |_| {});
        (s[18] != 0).then(|| decode(&s))
    }
    pub fn sweep(&self, shape: &Placed, m: Vec3, mut hit: impl FnMut(TileHit)) {
        self.run(3, Some(shape), Vec2::ZERO, Vec2::ZERO, m, 0., |s| {
            hit(decode(s))
        });
    }
    #[cfg(debug_assertions)]
    pub fn seed_sweep_listed(&self, p: Vec2, h: Vec2, m: Vec2) -> Option<TileHit> {
        let mut words = Vec::new();
        self.run(3, None, p, h, v(m), 0., |hit| {
            let used = words.len() as u32;
            let request = k::gt_append(hit, &mut words, used).unwrap();
            words.resize(usize::try_from(request).unwrap(), 0);
            assert_eq!(k::gt_append(hit, &mut words, used).unwrap(), 0);
        });
        let at = k::gt_best(&words).unwrap();
        (at != u32::MAX).then(|| decode(&words[at as usize..]))
    }
    #[cfg(debug_assertions)]
    pub fn sweep_work(&self, p: Vec2, h: Vec2, m: Vec2, full: bool) -> (u64, u64) {
        let s = self.run(if full { 5 } else { 4 }, None, p, h, v(m), 0., |_| {});
        (s[12] as u64, s[13] as u64)
    }
}
pub struct Obstacles<'a> {
    pub layer: &'a Layer,
    pub entity: Entity,
    pub on: u32,
}
impl Source for Obstacles<'_> {
    fn owner(&self) -> Entity {
        self.entity
    }
    fn on(&self) -> u32 {
        self.on
    }
    fn sweep(&self, shape: &Placed, m: Vec3, hit: &mut dyn FnMut(Part, Touch)) {
        self.layer
            .sweep(shape, m, |h| hit(Part::cell(h.cell), h.touch))
    }
    fn overlaps(&self, shape: &Placed) -> bool {
        self.layer.run(
            0,
            Some(shape),
            Vec2::ZERO,
            Vec2::ZERO,
            Vec3::ZERO,
            0.,
            |_| {},
        )[18]
            != 0
    }
}
impl Changes for Obstacles<'_> {
    fn changes(
        &self,
        seen: &mut Option<Rc<dyn Any>>,
        changed: &mut dyn FnMut(Part, Vec3, Vec3),
    ) -> bool {
        let before = seen.as_ref().and_then(|v| v.downcast_ref::<Layer>());
        let mut any = false;
        if let Some(old) = before {
            self.layer.changes(old, |[x, y]| {
                let mut r = [0.; 6];
                assert!(k::gt_region(x, y, &mut r).unwrap());
                changed(
                    Part::cell([k::gt_least(x).unwrap(), k::gt_least(y).unwrap()]),
                    Vec3::new(r[0], r[1], r[2]),
                    Vec3::new(r[3], r[4], r[5]),
                );
                any = true;
            });
        }
        let previous = before.is_some();
        let exclusive = seen
            .as_mut()
            .and_then(Rc::get_mut)
            .and_then(|q| q.downcast_mut::<Layer>());
        match k::gt_retain(previous, any, exclusive.is_some()).unwrap() {
            0 => true,
            2 => {
                *exclusive.unwrap() = self.layer.clone();
                true
            }
            code => {
                *seen = Some(Rc::new(self.layer.clone()));
                code != 1
            }
        }
    }
}
