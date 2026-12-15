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
    std::panic::set_hook(Box::new(|_| {}));
    for e in [owner, missing, stale] {
        match catch_unwind(AssertUnwindSafe(|| w.require::<Value>(e).0)) {
            Ok(value) => writeln!(out, "require {value}").unwrap(),
            Err(panic) => {
                let text = panic
                    .downcast_ref::<String>()
                    .map(String::as_str)
                    .or_else(|| panic.downcast_ref::<&str>().copied())
                    .unwrap();
                writeln!(out, "refused {text}").unwrap();
            }
        }
    }
    std::panic::set_hook(hook);
    std::fs::write(std::env::var("READ_BOUNDARY").unwrap(), out).unwrap();
}
