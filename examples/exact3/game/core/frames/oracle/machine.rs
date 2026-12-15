use exact_game_core::*;
use std::panic::{catch_unwind, AssertUnwindSafe};
// COMPARE
// ALLOCATE

fn compare<const R: u8>(full: bool) {
    let mut sim = Sim::new::<Scene<R>>((), 0, Identity::default()).unwrap();
    for (value, fail) in [(0, false), (1, false), (2, true), (2, false)] {
        sim.edit(|w| {
            *w.resource_mut::<Mode>() = Mode { value, fail };
            if fail {
                w.teleport(entity(0));
            }
        });
        if full {
            sim.present_all(&Settings::default()).unwrap();
        } else {
            sim.present(&Settings::default());
        }
        let l = sim.looks();
        let actual = if R == 0 || R == 2 {
            l.get::<Compared>(entity(0)).unwrap().0
        } else {
            l.instances::<Compared>()
                .find(|(_, v)| v.0 != 7)
                .unwrap()
                .1
                 .0
        };
        let sibling = l
            .instances::<Compared>()
            .find(|(_, v)| v.0 == 7)
            .unwrap()
            .1
             .0;
        println!(
            "compare {R} {full} {value} {fail} {} {} {} {} {} {}",
            l.serial(),
            l.len(),
            sim.looks_until().unwrap().0,
            l.breaks().len(),
            actual,
            sibling
        );
    }
}
fn cleanup<const N: u32>(changed: bool, again: bool) {
    let mut sim = Sim::new::<allocating::Scene<N>>((), 0, Identity::default()).unwrap();
    let present = |s: &mut Sim| s.present(&Settings::default());
    assert!(catch_unwind(AssertUnwindSafe(|| present(&mut sim))).is_err());
    let observed: Vec<_> = (0..N)
        .map(|i| {
            let held = sim.looks().get::<Allocated>(entity(i)).unwrap();
            (std::rc::Rc::downgrade(&held.allocation), held.trace.clone())
        })
        .collect();
    let emit = |phase: u32| {
        let mut row = vec![];
        for (allocation, trace) in &observed {
            let dropped = trace.dropped.borrow();
            row.extend([allocation.strong_count(), dropped.len()]);
            row.extend(dropped.iter());
        }
        println!("cleanup {N} {changed} {again} {phase} {row:?}");
    };
    emit(0);
    if again {
        observed[1].1.panic.set(true);
        assert!(catch_unwind(AssertUnwindSafe(|| present(&mut sim))).is_err());
        emit(1);
    }
    if changed {
        sim.edit(|w| {
            for i in 0..N {
                w.get_mut::<Value>(entity(i)).unwrap().0 += N;
            }
        });
    }
    present(&mut sim);
    emit(2);
    present(&mut sim);
    emit(3);
    drop(sim);
    emit(4);
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for full in [false, true] {
        compare::<0>(full);
        compare::<1>(full);
        compare::<2>(full);
        compare::<3>(full);
    }
    for changed in [false, true] {
        for again in [false, true] {
            cleanup::<2>(changed, again);
            cleanup::<16>(changed, again);
        }
    }
}
