
// Appended in scratch to core/tests/poison.rs so the recorder can use
// the actual test games and private call list without changing the crate.
pub fn record_interruptions() {
    for case in 1..=6 {
        let (mut sim, entities) = started(2);
        let cp = sim.checkpoint();
        let cause = match case {
            1 => {
                PANIC_IN.set("tick");
                panics(|| sim.step(1)).unwrap();
                "`tick`"
            }
            2 => {
                panics(|| sim.edit(|w| {
                    w.require_mut::<Anchor>(entities[0]).0 = 99;
                    panic!("an edit panics");
                })).unwrap();
                "`edit`"
            }
            3 => {
                sim.step(1);
                PANIC_IN.set("capability");
                panics(|| drop(sim.restore(&cp))).unwrap();
                "`restore`"
            }
            4 => {
                sim.step(1);
                sim.edit(|w| w.require_mut::<Fragile>(entities[0]).0.push('!'));
                PANIC_ON_DROP.set(true);
                panics(|| drop(sim.restore(&cp))).unwrap();
                "restoring over `Fragile` did not finish"
            }
            5 => {
                PANIC_ON_DROP.set(true);
                panics(|| { sim.edit(|w| w.despawn(entities[2])); }).unwrap();
                "removing a row of `Fragile` did not finish"
            }
            _ => {
                PANIC_ON_CLONE.set(true);
                panics(|| sim.edit(|w| w.require_mut::<Fragile>(entities[1]).0.push('!'))).unwrap();
                "copying a page of `Fragile` did not finish"
            }
        };
        PANIC_IN.set("");
        refuses(&mut sim, &cp, cause).unwrap();
        let why = panics(|| sim.step(1)).unwrap();
        let cause_id = if why.contains("Fragile") { 4 }
            else if why.contains("`tick`") { 1 }
            else if why.contains("`edit`") { 2 }
            else if why.contains("`restore`") { 3 }
            else { panic!("{why}") };
        let mut opened = cp.open();
        opened.step(2);
        println!("interrupt {case} {} {} {} {cause_id}", cp.tick().0, sim.tick().0,
                 opened.tick().0);
    }

    use dialed::{Dial, Dialed};
    for level in [2, 9] {
        let mut sim = Sim::new::<Dialed>(Dial { level: 1 }, 1, Identity::default()).unwrap();
        sim.hold_confirmation();
        sim.step(2);
        let cp = sim.checkpoint();
        sim.set_args(Dial { level: 2 });
        sim.step(1);
        sim.set_args(Dial { level: 9 });
        DROPPED.take();
        PANIC_ON_DROP_OF.set(Some(level));
        panics(|| drop(sim.restore(&cp))).unwrap();
        let dropped = DROPPED.take();
        refuses(&mut sim, &cp, "a panic unwound out of `restore`").unwrap();
        println!("retire {level} {} {} {} {}", cp.tick().0, sim.tick().0,
                 dropped.len(), dropped.iter().fold(0, |v, x| v * 10 + x));
    }
}

pub fn record_tally() {
    for (before, value) in [(0, 9), (4, 0), (u64::MAX, 1)] {
        let mut tally = brittle::Tally(before);
        let saved = tally.checkpoint();
        tally.0 = value;
        PANIC_IN.set("capability");
        let text = panics(|| tally.restore(&*saved)).unwrap();
        assert!(text.contains("a capability panics"));
        PANIC_IN.set("");
        let mut opened = brittle::Tally::default();
        opened.restore(&*saved);
        println!("tally {before} {value} {} {}", tally.0, opened.0);
    }
}

pub fn record_capture() {
    fn sample(sim: &mut Sim) -> (u64, u64) {
        let n = sim.world().query::<&Anchor>().iter().map(|(_, x)| u64::from(x.0)).sum();
        (n, sim.edit(|w| w.capability::<brittle::Tally>().0))
    }
    for n in [0, 1, 7] {
        let (mut sim, _) = started(n);
        let cp = sim.checkpoint();
        sim.step(1);
        let (later, _) = sample(&mut sim);
        let (opened, value) = sample(&mut cp.open());
        sim.restore(&cp).unwrap();
        let (restored, count) = sample(&mut sim);
        println!("capture {n} {later} {opened} {value} {restored} {count}");
    }
}
