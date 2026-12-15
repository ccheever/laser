// The registration validator also constructs each capability. Enable
// observation only around Checkpoint::open, which creates one new World.
struct Third;
stateless!(Third, "third");

thread_local! {
    static TRIAL: std::cell::RefCell<Option<(usize, Vec<(usize, String)>)>> =
        const { std::cell::RefCell::new(None) };
}

fn constructed(index: usize, key: exact_game_core::engine::EngineKey) {
    TRIAL.with_borrow_mut(|state| {
        if let Some((fail, events)) = state {
            events.push((index, format!("{key:?}")));
            if *fail == index { panic!("factory refused") }
        }
    });
}

struct Constructors<const N: usize, const K: usize>;
impl<const N: usize, const K: usize> Game for Constructors<N,K> {
    type Args = ();
    fn registration() -> Registration {
        let mut r = Registration::new();
        if N >= 1 { r = r.capability((K == 0).then(list), |key| {
            constructed(0, key);
            Box::<Probe>::default()
        }); }
        if N >= 2 { r = r.capability((K == 1).then(list), |key| {
            constructed(1, key);
            Box::new(Dropper)
        }); }
        if N >= 3 { r = r.capability((K == 2).then(list), |key| {
            constructed(2, key);
            Box::new(Third)
        }); }
        r
    }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

fn exercise<const N: usize, const K: usize>(seed: u64) {
    use std::io::Write;
    let mut sim = Sim::new::<Constructors<N,K>>((), seed, Identity::default()).unwrap();
    let checkpoint = sim.checkpoint();
    let mut trace = std::fs::OpenOptions::new().create(true).append(true)
        .open("factories.txt").unwrap();
    let id = list().id.0;
    for fail in 0..=N {
        TRIAL.set(Some((fail, vec![])));
        let opened = catch_unwind(AssertUnwindSafe(|| checkpoint.open()));
        let (_, events) = TRIAL.take().unwrap();
        assert_eq!(opened.is_ok(), fail == N);
        if let Err(payload) = &opened {
            assert_eq!(payload.downcast_ref::<&str>(), Some(&"factory refused"));
        }
        let tick = opened.as_ref().map(|s| s.tick().0).unwrap_or(u64::MAX);
        writeln!(trace, "{N} {K} {id} {} {seed} {fail} {tick} {}", exact_game_core::list().id.0, events.len()).unwrap();
        for (index, key) in events {
            writeln!(trace, "{index} {key}").unwrap();
        }
    }
}

#[test]
fn constructors_follow_registration() {
    exercise::<0, 3>(0);
    exercise::<1, 3>(1);
    exercise::<1, 0>(u64::MAX);
    exercise::<2, 0>(1 << 63);
    exercise::<3, 1>(7);
    exercise::<3, 2>(42);
    exercise::<3, 3>(13);
}
