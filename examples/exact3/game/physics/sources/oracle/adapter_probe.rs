// Same window adapter, with failure injection at its two ABI calls.
use exact_game_core::math::{Pose, Vec3};
use exact_game_physics_sources::rigid::{self, SourceMotion, Window};
use std::sync::atomic::{AtomicBool, Ordering};
mod bridge;
static SKIP: AtomicBool = AtomicBool::new(false);

mod k {
    use super::*;
    pub fn ps_bounds(op: u32, a: &[u32], out: &mut [u32]) -> Result<u32, bridge::LaserError> {
        if SKIP.load(Ordering::Relaxed) {
            return Ok(0);
        }
        bridge::ps_bounds(op, a, out)
    }
    pub fn ps_project(a: &[u32], out: &mut [u32]) -> Result<u32, bridge::LaserError> {
        if SKIP.load(Ordering::Relaxed) {
            return Ok(0);
        }
        bridge::ps_project(a, out)
    }
}
#[path = "window_adapter.rs"]
mod adapter;
mod ordered_probe;
mod scaling;
mod owned_probe;
mod entry_probe;
fn main() {
    entry_probe::run();
    owned_probe::run();
    if std::env::var_os("PS_PROBE_ONLY").is_some() { return; }
    ordered_probe::ordered_probe();
    scaling::scaling();
    let mut pose = Pose::IDENTITY;
    pose.translation = Vec3::new(1., 2., 3.);
    let m = SourceMotion::Jump {
        previous: Some(Pose::IDENTITY),
        current: pose,
    };
    let b = Window {
        min: Vec3::new(-1., -2., -3.),
        max: Vec3::new(3., 4., 5.),
    };
    let mut expected = Vec::new();
    exact_game_physics_sources::windows(b, m, false, |w| expected.push(w));
    let end = exact_game_physics_sources::at_end(b, m, false);
    let both = exact_game_physics_sources::union(b, end);
    pose.translation.z = 0.;
    let projected = SourceMotion::Jump {
        previous: Some(Pose::IDENTITY),
        current: pose,
    };
    for bypass in [false, true] {
        SKIP.store(bypass, Ordering::Relaxed);
        let mut actual = Vec::new();
        adapter::windows(b, m, false, |w| actual.push(w));
        assert_eq!(expected == actual, !bypass);
        assert_eq!(adapter::at_end(b, m, false) == end, !bypass);
        assert_eq!(adapter::union(b, end) == both, !bypass);
        assert_eq!(adapter::section(m, true) == projected, !bypass);
    }
    println!("window adapter bypasses refused");
}
