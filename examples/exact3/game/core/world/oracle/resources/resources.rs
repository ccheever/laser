use std::io::Write;

fn record(row: &[u64]) {
    let path = format!("resources/{}.bin", std::thread::current().name().unwrap());
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
    for word in row { f.write_all(&word.to_le_bytes()).unwrap(); }
}

fn local_label(id: u32) -> u64 {
    thread_local! {
        static KEYS: std::cell::RefCell<Vec<u32>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    KEYS.with_borrow_mut(|ids| {
        if let Some(i) = ids.iter().position(|k| *k == id) { return i as u64; }
        ids.push(id);
        (ids.len()-1) as u64
    })
}

thread_local! { static HZ: Cell<u32> = const { Cell::new(60) }; }
struct ResourceGame;
impl Game for ResourceGame {
    type Args = ();
    fn registration() -> Registration { Registration::new().hz(HZ.with(Cell::get)).list(list()) }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

fn check_after(sim: &mut Sim, op: u64, arg: u32, refused: bool) {
    use exact_game_core::data::Hasher;
    sim.edit(|w| {
        let v = w.try_resource::<Counter>();
        let mut writer = Writer::new();
        writer.bool(v.is_some());
        if let Some(row) = &v { row.encode(&mut writer); }
        let mut hash = Hasher::new();
        hash.bytes(writer.as_bytes());
        assert_eq!(writer.as_bytes().len(), if v.is_some() { 5 } else { 1 });
        record(&[op, arg as u64, refused as u64, v.is_some() as u64,
                 v.as_ref().map_or(0, |row| row.n) as u64, hash.finish()]);
    });
    assert_eq!(sim.hash(), sim.hash_uncached());
}

#[test]
fn seeded_resource_transactions() {
    let mut state = 0xa2db_319eu32;
    for seed in 0..12 {
        let mut sim = Sim::new::<ResourceGame>((), seed, Identity::default()).unwrap();
        sim.hold_confirmation();
        let mut snapshot = sim.checkpoint();
        check_after(&mut sim, 0, 0, false);
        for i in 0..80 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            let op = if i < 10 { [6, 1, 3, 2, 4, 5, 7, 8, 9, 1][i] }
                     else { 1 + ((state >> 25) % 9) as u64 };
            let mut refused = false;
            match op {
                1 => sim.edit(|w| w.insert_resource(Counter { n: state })),
                2 => sim.edit(|w| {
                    let mut r = w.resource_mut::<Counter>();
                    r.n = r.n.wrapping_add(state);
                    r.n = r.n.wrapping_add(1);
                }),
                3 => snapshot = sim.checkpoint(),
                4 => sim.restore(&snapshot).unwrap(),
                5 => sim.edit(|w| {
                    let r = w.resource_mut::<Counter>();
                    refused = catch_unwind(AssertUnwindSafe(|| drop(w.try_resource::<Counter>()))).is_err();
                    drop(r);
                }),
                6 => sim.edit(|w| {
                    refused = catch_unwind(AssertUnwindSafe(|| drop(w.resource::<Counter>()))).is_err();
                }),
                7 => sim.edit(|w| {
                    let r = w.resource::<Counter>();
                    let other = w.resource::<Counter>();
                    refused = catch_unwind(AssertUnwindSafe(|| drop(w.resource_mut::<Counter>()))).is_err();
                    drop((other,r));
                }),
                8 => sim.edit(|w| drop(w.resource_mut::<Counter>())),
                9 => sim.edit(|w| {
                    let r = w.resource_mut::<Counter>();
                    refused = catch_unwind(AssertUnwindSafe(|| drop(w.resource_mut::<Counter>()))).is_err();
                    drop(r);
                }),
                _ => unreachable!(),
            }
            check_after(&mut sim, op, state, refused);
        }
    }
}

#[test]
fn rates() {
    for hz in [1u32, 2, 3, 7, 24, 30, 59, 60, 120, 144, 999, 1000, 16777215, 16777217, u32::MAX] {
        HZ.with(|rate| rate.set(hz));
        let mut sim = Sim::new::<ResourceGame>((), 47, Identity::default()).unwrap();
        sim.step(1);
        sim.edit(|w| record(&[13, hz as u64, w.dt().to_bits() as u64, w.hz() as u64]));
    }
}

#[test]
fn unwinding_releases_public_guards() {
    let mut sim = Sim::new::<ResourceGame>((), 42, Identity::default()).unwrap();
    sim.edit(|w| {
        assert!(w.try_resource::<Counter>().is_none());
        assert!(catch_unwind(AssertUnwindSafe(|| drop(w.resource_mut::<Counter>()))).is_err());
        w.insert_resource(Counter { n: 9 });
        let read = catch_unwind(AssertUnwindSafe(|| {
            let _a = w.resource::<Counter>();
            let _b = w.try_resource::<Counter>().unwrap();
            panic!("two readers");
        })).unwrap_err();
        assert_eq!(read.downcast_ref::<&str>(), Some(&"two readers"));
        let write = catch_unwind(AssertUnwindSafe(|| {
            let mut r = w.resource_mut::<Counter>();
            r.n += 1;
            panic!("one writer");
        })).unwrap_err();
        assert_eq!(write.downcast_ref::<&str>(), Some(&"one writer"));
        assert_eq!(w.resource::<Counter>().n, 10);
        w.resource_mut::<Counter>().n += 2;
        assert_eq!(w.try_resource::<Counter>().unwrap().n, 12);
    });
}
