use super::spatial_math::{matrix, quat_in, vec_in, vec_out};
use super::*;
use exact_game_physics_core::wide::Point;
use p3_bridge as k;

#[derive(Clone, Copy, Default, PartialEq)]
#[repr(u32)]
pub(super) enum Axes {
    Free,
    Steady,
    #[default]
    Singular,
}
impl Axes {
    pub fn of(i: Mat3Sym) -> Self {
        match k::p3_classify(&matrix(i)).unwrap() {
            0 => Self::Free,
            1 => Self::Steady,
            2 => Self::Singular,
            status => panic!("unexpected axis tag {status}"),
        }
    }
}

fn angular(b: &Body) -> k::P3Turn {
    let [x, y, z] = b.momentum.unwrap_or_default().0;
    k::P3Turn {
        rate: vec_in(b.spin),
        held: b.momentum.is_some(),
        momentum: k::PcPoint { x, y, z },
    }
}
pub(super) fn normal_spin(b: &Body, n: V) -> V {
    vec_out(
        k::p3_project(
            quat_in(b.rot),
            &matrix(b.mass.inv_inertia),
            b.axes as u32,
            &angular(b),
            vec_in(n),
        )
        .unwrap(),
    )
}
pub(super) fn speed_bound(b: &Body) -> f32 {
    k::p3_bound(
        quat_in(b.rot),
        &matrix(b.mass.inv_inertia),
        b.axes as u32,
        &angular(b),
    )
    .unwrap()
}
#[derive(Clone, Copy, Default)]
pub(super) struct Turn {
    pub rate: V,
    held: bool,
    momentum: k::PcPoint,
}
impl From<k::P3Turn> for Turn {
    fn from(t: k::P3Turn) -> Self {
        Self {
            rate: vec_out(t.rate),
            held: t.held,
            momentum: t.momentum,
        }
    }
}
impl Turn {
    pub fn straight(rate: V) -> Self {
        k::p3_turn_straight(vec_in(rate)).unwrap().into()
    }
    pub fn new(b: &Body, h: f32) -> Self {
        k::p3_begin(
            quat_in(b.rot),
            &matrix(b.mass.inv_inertia),
            b.axes as u32,
            &angular(b),
            h,
        )
        .unwrap()
        .into()
    }
    pub fn finish(self, b: &mut Body) {
        let turn = k::P3Turn {
            rate: vec_in(self.rate),
            held: self.held,
            momentum: self.momentum,
        };
        let r = k::p3_finish(
            quat_in(b.rot),
            &matrix(b.mass.inv_inertia),
            b.axes as u32,
            &angular(b),
            &turn,
        )
        .unwrap();
        let k::PcPoint { x, y, z } = r.momentum;
        b.momentum = r.held.then_some(Point([x, y, z]));
        b.spin = vec_out(r.rate);
    }
}
