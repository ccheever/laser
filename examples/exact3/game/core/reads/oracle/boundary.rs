// Run unchanged on each side, in the single-threaded private fixture.
fn boundary(w: &Read, owner: Entity, missing: Entity, stale: Entity) {
    use crate::read::{Dependencies, Dependency as D};
    use std::fmt::Write;
    use std::panic::{catch_unwind, AssertUnwindSafe};
    let mut out = String::new();
    let mut deps = Dependencies::default();
    for slot in [0, 63, 64, 191, 4095] {
        deps.mark(slot);
        writeln!(
            out,
            "bit {slot} {} {}",
            deps.has(slot),
            deps.words().count()
        )
        .unwrap();
    }
    deps.clear();
    deps.contract(0, 0);
    writeln!(out, "cleared {} {}", deps.has(0), deps.own.capacity()).unwrap();
    let values = [
        D::Row(usize::MAX, u32::MAX),
        D::Column(usize::MAX),
        D::Resource(usize::MAX),
        D::Look(0, u64::MAX),
        D::Life(0),
        D::Lives,
        D::Epoch(0),
        D::Tick,
        D::Revision,
        D::Reset,
        D::Before((u32::MAX, 1)),
    ];
    for d in values {
        writeln!(
            out,
            "{d:?} {} {:?} {:?}",
            d.kind(),
            d.column(),
            d.cmp(&D::Lives)
        )
        .unwrap();
    }
    let instance = w.world_instance();
    writeln!(out, "{instance:?} {}", instance == &instance.clone()).unwrap();
    let hook = std::panic::take_hook();
    // Preserve the actual panic site before the general test logger normalizes it.
    let site = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
    let record = site.clone();
    std::panic::set_hook(Box::new(move |panic| {
        if let Some(at) = panic.location() {
            *record.lock().unwrap() = format!("{}:{}:{}", at.file(), at.line(), at.column());
        }
    }));
    for e in [owner, missing, stale] {
        site.lock().unwrap().clear();
        match catch_unwind(AssertUnwindSafe(|| w.require::<Value>(e).0)) {
            Ok(value) => writeln!(out, "require {value}").unwrap(),
            Err(panic) => {
                let text = panic
                    .downcast_ref::<String>()
                    .map(String::as_str)
                    .or_else(|| panic.downcast_ref::<&str>().copied())
                    .unwrap();
                writeln!(out, "refused {text} at {}", site.lock().unwrap()).unwrap();
            }
        }
    }
    #[cfg(target_pointer_width = "64")]
    {
        use crate::read::Recorder;
        let wide = 1usize << 32;
        let last = usize::MAX;
        let message = |p: Box<dyn std::any::Any + Send>| {
            p.downcast_ref::<String>()
                .cloned()
                .unwrap_or_else(|| p.downcast_ref::<&str>().unwrap().to_string())
        };
        for s in [0, 63, 64, 127, 4095] {
            deps.mark(s);
        }
        for slot in [0, wide - 1, wide, wide + 63, last] {
            let result = catch_unwind(|| deps.has(slot)).map_err(message);
            writeln!(out, "has {slot} {result:?}").unwrap();
        }
        for (a, b, seed) in [
            (wide, 0, 1),
            (0, wide, 2),
            (wide, wide, 0),
            (64, 1 << 40, 0),
            (last / 4, last / 4, 3),
            (last / 4 + 1, 0, 1),
            (0, last, 3),
            (last, 0, 1),
            (0, 0, 3),
            (1, 1, 3),
        ] {
            let mut d = Dependencies::default();
            if seed & 1 != 0 {
                d.mark(128);
            }
            if seed & 2 != 0 {
                d.other.push(D::Tick);
            }
            let result = catch_unwind(AssertUnwindSafe(|| d.contract(a, b))).map_err(message);
            writeln!(
                out,
                "contract {a} {b} {result:?} {} {} {} {}",
                d.own.len(),
                d.other.len(),
                d.own.capacity(),
                d.other.capacity()
            )
            .unwrap();
        }
        for (slot, e, active, faults) in [
            (
                wide,
                Entity {
                    index: 2,
                    generation: 0,
                },
                true,
                0,
            ),
            (last, missing, true, 0),
            (last, owner, false, 0),
            (last, owner, true, 1 << 10),
            (wide, stale, true, 0),
            (wide, owner, false, 1 << 10),
        ] {
            let r = Recorder {
                world: w.world,
                wake: Default::default(),
                active: active.into(),
                owner: Some(owner).into(),
                reads: Default::default(),
                outside: Default::default(),
                faults,
                aborted: false.into(),
            };
            let result = catch_unwind(AssertUnwindSafe(|| r.row(slot, e))).map_err(message);
            writeln!(
                out,
                "row {slot} {} {} {active} {faults} {result:?} {:?} {:?}",
                e.index,
                e.generation,
                r.reads.borrow().other,
                r.outside.borrow().other
            )
            .unwrap();
        }
    }
    {
        use crate::read::{Recorder, Recording};
        let r = Recorder {
            world: w.world,
            wake: Default::default(),
            active: true.into(),
            owner: Some(missing).into(),
            reads: Default::default(),
            outside: Default::default(),
            faults: 0,
            aborted: false.into(),
        };
        let observed = Read {
            recorder: Some(&r),
            ..*w
        };
        drop(observed.query::<&Value>().with::<Filter>().iter());
        writeln!(
            out,
            "query {missing} {:?} {:?}",
            r.reads.borrow().words().collect::<Vec<_>>(),
            r.reads.borrow().other
        )
        .unwrap();
        exact_game_store::ReadObserver::column(&r, w.world.schema.columns[0].id);
        writeln!(out, "first column {:?}", r.reads.borrow().other).unwrap();
        for unwind in [false, true, false, true] {
            r.active.set(true);
            let result = catch_unwind(AssertUnwindSafe(|| {
                let _scope = Recording(&r);
                if unwind {
                    panic!("unwind a recording");
                }
            }));
            assert_eq!(result.is_err(), unwind);
            writeln!(
                out,
                "finish {unwind} {} {}",
                r.active.get(),
                r.aborted.get()
            )
            .unwrap();
        }
    }
    std::panic::set_hook(hook);
    std::fs::write(std::env::var("READ_BOUNDARY").unwrap(), out).unwrap();
}
