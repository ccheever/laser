#[derive(Default)]
struct ObservedTick {
    n: u32,
    tick: u64,
    counts: u32,
    turns: u32,
    digest: u64,
}
thread_local! {
    static TWIN_TICKS: std::cell::RefCell<Vec<ObservedTick>> = const { std::cell::RefCell::new(Vec::new()) };
}
fn observe_start(n: u32, tick: u64) {
    TWIN_TICKS.with(|log| log.borrow_mut().push(ObservedTick {
        n, tick, digest: 0xcbf29ce484222325, ..ObservedTick::default()
    }));
}
fn observe_values(values: &[u32], turn: bool) {
    TWIN_TICKS.with(|log| {
        let mut ticks = log.borrow_mut();
        let event = ticks.last_mut().unwrap();
        if turn { event.turns += 1 } else { event.counts += 1 }
        for word in values {
            event.digest = (event.digest ^ u64::from(*word)).wrapping_mul(0x100000001b3);
        }
    });
}
fn observe_twins(a: &Sim, b: &Sim, script: &Script, seed: u64) -> bool {
    use std::io::Write;
    let found = first_order_dependence(a, b, script);
    let ticks = TWIN_TICKS.with(|log| std::mem::take(&mut *log.borrow_mut()));
    if !ticks.is_empty() {
        let mut log = std::fs::OpenOptions::new().append(true).create(true).open("visits.txt").unwrap();
        writeln!(log, "{} {seed} {} {}", ticks[0].n, script.ticks,
                 found.as_ref().map_or(0, |diff| diff.tick.0+1)).unwrap();
        for visit in ticks {
            writeln!(log, "{} {} {} {}", visit.tick, visit.counts, visit.turns, visit.digest).unwrap();
        }
    }
    found.is_some()
}

#[test]
fn short_twin_order() {
    let mut a = Sim::new::<Twins<true>>(Layout::of(12, true, true), 5, Identity::default()).unwrap();
    let b = a.permuted(29);
    assert!(!observe_twins(&a, &b, &Script { events: Vec::new(), ticks: 4 }, 29));
}
