struct Extra;
struct Missing;
stateless!(Extra, "extra");
stateless!(Missing, "missing");

thread_local! {
    static LOOKUP: std::cell::RefCell<Option<Vec<String>>> = const { std::cell::RefCell::new(None) };
}

fn visited(name: &str, write: bool) {
    LOOKUP.with_borrow_mut(|log| {
        if let Some(log) = log {
            log.push(format!("{}{name}", if write { 'w' } else { 'r' }));
        }
    });
}

fn traced<T>(order: &str, name: &str, write: bool, f: impl FnOnce() -> T) -> T {
    use std::io::Write;
    LOOKUP.set(Some(Vec::new()));
    let result = catch_unwind(AssertUnwindSafe(f));
    let calls = LOOKUP.take().unwrap();
    let mut file = std::fs::OpenOptions::new().create(true).append(true)
        .open("capabilities.txt").unwrap();
    writeln!(file, "{order} {name} {} {}{}", write as u8, result.is_ok() as u8,
             calls.iter().map(|s| format!(" {s}")).collect::<String>()).unwrap();
    match result {
        Ok(value) => value,
        Err(payload) => std::panic::resume_unwind(payload),
    }
}

struct Search<const N: usize>;
impl<const N: usize> Game for Search<N> {
    type Args = ();
    fn registration() -> Registration {
        let mut r = Registration::new();
        if N >= 1 { r = r.capability(None, |_| Box::new(Dropper)); }
        if N >= 2 { r = r.capability(None, |_| Box::new(Extra)); }
        if N >= 3 { r = r.capability(None, |_| Box::<Probe>::default()); }
        r
    }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

fn check<const N: usize>(order: &str) {
    let mut sim = Sim::new::<Search<N>>((), 7, Identity::default()).unwrap();
    sim.edit(|w| {
        let mut seed = 0xcafe_0e11u32;
        for i in 0..24 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let mode = if i < 8 { i } else { seed >> 29 };
            let write = mode & 1 != 0;
            let name = ["Dropper", "Extra", "Probe", "Missing"][(mode >> 1) as usize];
            let attempt = catch_unwind(AssertUnwindSafe(|| {
                traced(order, name, write, || match mode {
                    0 => { let _ = w.capability::<Dropper>(); }
                    1 => { let _ = w.capability_mut::<Dropper>(); }
                    2 => { let _ = w.capability::<Extra>(); }
                    3 => { let _ = w.capability_mut::<Extra>(); }
                    4 => { let _ = w.capability::<Probe>(); }
                    5 => { let _ = w.capability_mut::<Probe>(); }
                    6 => { let _ = w.capability::<Missing>(); }
                    _ => { let _ = w.capability_mut::<Missing>(); }
                })
            }));
            assert_eq!(attempt.is_ok(), (mode >> 1) < N as u32);
            if let Err(payload) = attempt {
                let reason = payload.downcast_ref::<String>().unwrap();
                assert!(reason.contains(name) && reason.contains("not registered"));
                use std::io::Write;
                let full = match mode >> 1 {
                    0 => std::any::type_name::<Dropper>(),
                    1 => std::any::type_name::<Extra>(),
                    2 => std::any::type_name::<Probe>(),
                    _ => std::any::type_name::<Missing>(),
                };
                let mut file = std::fs::OpenOptions::new().create(true).append(true)
                    .open("capability_reasons.txt").unwrap();
                writeln!(file, "{full}\t{reason}").unwrap();
            }
        }
    });
}

#[test]
fn seeded_capabilities() {
    check::<0>("-");
    check::<1>("Dropper");
    check::<2>("Dropper,Extra");
    check::<3>("Dropper,Extra,Probe");
}
