use crate::rc_native as k;
use exact_game_core::math::{Pose, Vec3};

#[derive(Clone, Copy, Debug)]
pub(crate) struct Box3 {
    pub lo: Vec3,
    pub hi: Vec3,
}

impl Box3 {
    pub(super) fn raw(self) -> k::RcBox3 {
        let Self { lo, hi } = self;
        k::RcBox3 {
            lo_x: lo.x.to_bits(),
            lo_y: lo.y.to_bits(),
            lo_z: lo.z.to_bits(),
            hi_x: hi.x.to_bits(),
            hi_y: hi.y.to_bits(),
            hi_z: hi.z.to_bits(),
        }
    }
    pub(super) fn decoded(b: k::RcBox3) -> Self {
        let f = f32::from_bits;
        Self {
            lo: Vec3::new(f(b.lo_x), f(b.lo_y), f(b.lo_z)),
            hi: Vec3::new(f(b.hi_x), f(b.hi_y), f(b.hi_z)),
        }
    }
    pub fn union(&mut self, b: Self) {
        *self = Self::decoded(k::rc_box_union(&self.raw(), &b.raw(), cfg!(target_arch = "aarch64")).unwrap());
    }
}

#[cfg(test)]
pub(crate) const OVERFLOW: u32 = 1 << 31;
pub(super) fn pose(p: Pose) -> [u32; 10] {
    let (t, q, s) = (p.translation, p.rotation, p.scale);
    [t.x, t.y, t.z, q.x, q.y, q.z, q.w, s.x, s.y, s.z].map(f32::to_bits)
}

#[cfg(test)]
fn morton(p: Vec3, radius: f32, cell: f32) -> u32 {
    k::rc_morton(
        p.x.to_bits(),
        p.y.to_bits(),
        p.z.to_bits(),
        radius.to_bits(),
        cell.to_bits(),
    )
    .unwrap()
}

#[cfg(test)]
fn world(b: Box3, (a, z): (Pose, Pose)) -> Option<Box3> {
    let words = [pose(a), pose(z)];
    let v = k::rc_world_box(&b.raw(), words.as_flattened()).unwrap();
    k::rc_box_valid(&v).unwrap().then(|| Box3::decoded(v))
}

#[cfg(all(test, debug_assertions))]
struct Plane {
    inward: [f64; 4],
}
pub(crate) struct Planes(#[cfg(all(test, debug_assertions))] [Plane; 6], [u64; 54]);
impl Planes {
    pub(super) fn words(&self) -> &[u64;54] {
        let Self(.., words) = self;
        words
    }
    pub fn new(m: &[f32; 16]) -> Self {
        let mut words = [0; 54];
        assert!(k::rc_planes(&m.map(f32::to_bits), &mut words).unwrap());
        Self(
            #[cfg(all(test, debug_assertions))]
            std::array::from_fn(|i| Plane {
                inward: std::array::from_fn(|j| f64::from_bits(words[9 * i + j + 1])),
            }),
            words,
        )
    }
    pub fn outside(&self, b: Box3) -> bool {
        let Self(.., words) = self;
        k::rc_outside(words, &b.raw()).unwrap()
    }
}
#[cfg(test)]
#[path = "../../tests/unit/cull_geometry.rs"]
mod tests;
