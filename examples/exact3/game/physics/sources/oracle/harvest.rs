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
