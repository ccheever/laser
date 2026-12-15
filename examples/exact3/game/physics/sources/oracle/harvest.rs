include!("wire.rs");
use exact_game_physics_sources as reference;
use std::{cell::RefCell, collections::BTreeSet, io::Write};

thread_local! {
    static LOG: RefCell<Log> = RefCell::new(Log(BTreeSet::new()));
}
struct Log(BTreeSet<Vec<u32>>);
impl Drop for Log {
    fn drop(&mut self) {
        let dir = std::env::var_os("PS_LOG").unwrap();
        let path = std::path::Path::new(&dir).join(format!(
            "{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let mut file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
        for row in &self.0 {
            for word in row {
                file.write_all(&word.to_le_bytes()).unwrap();
            }
        }
        file.flush().unwrap();
    }
}
fn record(op: u32, args: &[u32], result: &[u32]) {
    let mut row = vec![op, args.len() as u32, result.len() as u32];
    row.extend(args);
    row.extend(result);
    LOG.with_borrow_mut(|log| {
        log.0.insert(row);
    });
}
pub fn windows(b: Window, m: Motion, planar: bool, mut visit: impl FnMut(Window)) {
    let mut a = Vec::new();
    reference::windows(b, m, planar, |w| {
        a.extend(bounds(w));
        visit(w)
    });
    record(0, &input(b, m, planar), &a);
}
pub fn at_end(b: Window, m: Motion, planar: bool) -> Window {
    let w = reference::at_end(b, m, planar);
    record(1, &input(b, m, planar), &bounds(w));
    w
}
pub fn union(a: Window, b: Window) -> Window {
    let w = reference::union(a, b);
    record(2, &[bounds(a), bounds(b)].concat(), &bounds(w));
    w
}
#[test]
fn boundaries() {
    audit_edges();
    let mut seed = 811u32;
    let mut sample = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed as i32) as f32 / 16384.
    };
    for i in 0..40 {
        let mut p = Pose::IDENTITY;
        let mut q = p;
        if i > 0 {
            p.translation = Vec3::new(sample(), sample(), sample());
        }
        if i > 1 {
            q.translation = Vec3::new(sample(), sample(), sample());
        }
        if i > 2 {
            q.rotation = Quat {
                x: 0.5,
                y: 0.5,
                z: 0.5,
                w: 0.5,
            };
        }
        if i == 4 {
            p.scale = Vec3::splat(2.);
            p.translation = Vec3::ZERO;
        }
        let b = Window {
            min: Vec3::new(-3., -0., -1.),
            max: Vec3::new(1., 2., 4.),
        };
        let m = match i % 4 {
            0 => Motion::Advance {
                previous: p,
                current: q,
            },
            1 => Motion::Jump {
                previous: Some(p),
                current: q,
            },
            2 => Motion::Jump {
                previous: None,
                current: q,
            },
            _ => Motion::Fixed,
        };
        for planar in [false, true] {
            windows(b, m, planar, |_| {});
            union(b, at_end(b, m, planar));
        }
    }
}

// Neither the linear error bound nor the rotation chord can omit the
// all-high corner. Exercise each sign orientation with separate endpoints.
fn audit_edges() {
    let half = std::f32::consts::FRAC_1_SQRT_2;
    let s = 0.5f32 / 3.0f32.sqrt();
    let shapes = [
        ([0., 0., 0.], [10., 20., 30.]),
        (
            [26.228413, 0.98623754, 6.6311054],
            [54.797928, 28.985947, 32.664467],
        ),
    ];
    for (lo, hi) in shapes {
        for sign in 0..8 {
            let mut a = lo;
            let mut z = hi;
            for i in 0..3 {
                if sign & (1 << i) != 0 {
                    a[i] = -hi[i];
                    z[i] = -lo[i];
                }
            }
            let b = Window {
                min: Vec3::new(a[0], a[1], a[2]),
                max: Vec3::new(z[0], z[1], z[2]),
            };
            for ([x, y, z, w], [tx, ty, tz]) in [
                ([0., 0., 0., -1.], [0., 0., 0.]),
                ([half, -half, 0., 0.], [1., 2., 3.]),
                ([s, s, s, 3.0f32.sqrt() / 2.], [1., 2., 3.]),
                (
                    [0.44861984, -0.50186938, 0.73834181, -0.041457236],
                    [4.4523983, 0.94433725, 6.0560918],
                ),
            ] {
                let current = Pose {
                    rotation: Quat { x, y, z, w },
                    translation: Vec3::new(tx, ty, tz),
                    ..Pose::IDENTITY
                };
                for motion in [
                    Motion::Advance {
                        previous: Pose::IDENTITY,
                        current,
                    },
                    Motion::Jump {
                        previous: None,
                        current,
                    },
                ] {
                    windows(b, motion, false, |_| {});
                    at_end(b, motion, false);
                }
            }
        }
    }
    let point = |v| Window {
        min: Vec3::splat(v),
        max: Vec3::splat(v),
    };
    for (a, b) in [(0., -0.), (-0., 0.)] {
        union(point(a), point(b));
        union(
            Window {
                min: Vec3::splat(a),
                max: Vec3::new(10., 20., 30.),
            },
            Window {
                min: Vec3::splat(b),
                max: Vec3::splat(a),
            },
        );
    }
}
