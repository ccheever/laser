use exact_game_core::*;
use std::cell::Cell;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::rc::Rc;

// SCENE
// CONTROL
thread_local! {
    static C: Rc<Control> = Rc::new(Control::default());
}
struct Trial<const KEY: bool, const TIMER: bool>;
impl<const KEY: bool, const TIMER: bool> Game for Trial<KEY, TIMER> {
    type Args = ();
    fn registration() -> Registration {
        if TIMER {
            TrackedScene::<false>::registration()
        } else {
            Scene::registration()
        }
    }
    fn setup(w: &mut World, _: &()) {
        Scene::setup(w, &());
    }
    fn tick(_: &mut World, _: &Input, _: &()) {}
    fn present(w: &Read, p: &mut Present, s: &Settings) {
        let v = w.resource::<Amount>().0;
        C.with(|c| {
            if KEY {
                p.each_always::<Member>(w, |_, _, out| {
                    let _ = w.resource::<Amount>();
                    out.instance(&v).look(Fragile {
                        value: v,
                        copy: 0,
                        control: c.clone(),
                    });
                });
            } else {
                fragile_scene(w, p, c, v, s.dark);
            }
        });
    }
}
fn run<const KEY: bool, const TIMER: bool>(case: u32, at: u32, start: u32) {
    let c = C.with(Rc::clone);
    let mut sim = Sim::new::<Trial<KEY, TIMER>>((), 0, Identity::default()).unwrap();
    let mut emit = |v: u32, remove: bool| {
        sim.edit(|w| {
            w.resource_mut::<Amount>().0 = v;
            if v != start {
                w.teleport(Entity {
                    index: 0,
                    generation: 0,
                });
            }
        });
        let result = catch_unwind(AssertUnwindSafe(|| {
            sim.present(&Settings {
                dark: remove,
                ..Settings::default()
            })
        }));
        let failure = result
            .err()
            .map_or(0, |p| match p.downcast_ref::<&str>().copied() {
                Some("clone failure") => 1,
                Some("until failure") => 2,
                Some("drop failure") => 3,
                _ => std::panic::resume_unwind(p),
            });
        let l = sim.looks();
        let mut row = vec![
            case,
            at,
            start,
            v,
            remove as u32,
            failure,
            l.serial() as u32,
            l.breaks().len() as u32,
            sim.looks_until().map_or(u32::MAX, |t| t.0 as u32),
            l.changes(l.serial() - 1).count() as u32,
        ];
        let mut vals = l.instances::<Fragile>();
        for i in 0..3 {
            let item = if KEY {
                vals.next().and_then(|(o, _)| l.row::<Fragile>(o))
            } else {
                l.row::<Fragile>(&Owner::Entity(Entity {
                    index: i,
                    generation: 0,
                }))
            };
            if let Some((now, prior)) = item {
                row.extend([
                    1,
                    now.value,
                    now.copy,
                    prior.is_some() as u32,
                    prior.map_or(0, |x| x.value),
                    prior.map_or(0, |x| x.copy),
                ]);
            } else {
                row.extend([0; 6]);
            }
        }
        println!("{row:?}");
    };
    emit(start, false);
    if case >= 3 {
        emit(start + 10, false);
    }
    match case {
        1 => c.clone.set(at),
        2 => c.until.set(at),
        3 => c.drop_value.set(Some((start + at, 1))),
        4 => c.drop_value.set(Some((start + 10 + at, 0))),
        _ => unreachable!(),
    }
    let v = start + if case >= 3 { 20 } else { 10 };
    emit(v, case == 4);
    c.clone.set(0);
    c.until.set(0);
    c.drop_value.set(None);
    emit(v, case == 4);
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for n in [0, 1, 2, 3, 4] {
        run::<true, false>(1, n, 0);
        run::<false, true>(2, n, 0);
    }
    for i in [0, 1, 2, 3] {
        run::<false, false>(3, i, 0);
        run::<false, false>(4, i, 0);
    }
    let mut seed = 0x5b23a301u32;
    for _ in 0..8 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let start = 1 + (seed >> 16) % 220;
        run::<true, false>(1, seed % 5, start);
        run::<false, true>(2, seed % 5, start);
        run::<false, false>(3, seed % 4, start);
        run::<false, false>(4, seed % 4, start);
    }
}
