#[cfg(test)]
mod session_audit_probe_delivery {
    use super::{Deliveries, Entry, Seed};
    use exact_game_core::{
        components, CueKind, Game, Identity, Input, Present, Read, Registration, Settings, Sim,
        ViewTick, World,
    };
    const PING: CueKind = CueKind::named("probe.ping");
    components! { cues: [PING], }
    struct GameWithCue;
    impl Game for GameWithCue {
        type Args = ();
        fn registration() -> Registration {
            Registration::new().list(list())
        }
        fn setup(_: &mut World, _: &()) {}
        fn tick(w: &mut World, _: &Input, _: &()) {
            w.emit("tick", w.tick().0);
            w.cue(PING, None, w.tick().0);
        }
        fn present(_: &Read, _: &mut Present, _: &Settings) {}
        fn view(_: &Read, _: &mut ViewTick) {}
    }
    #[test]
    fn trace() {
        let mut q = Deliveries::default();
        let _reader = q.reader();
        let mut sim = Sim::new::<GameWithCue>((), 1, Identity::default()).unwrap();
        sim.step(3);
        q.seed = Some(Seed::Early);
        q.deliver(&mut sim);
        let early = q.held.len();
        assert!(early > 0);
        q.seed = Some(Seed::Retag);
        let mut next = Sim::new::<GameWithCue>((), 2, Identity::default()).unwrap();
        q.deliver(&mut next);
        let rows: Vec<_> = q
            .held
            .iter()
            .map(|e| match e {
                Entry::Out { history, .. } => (0, *history),
                Entry::Replaced { old, new } => (old + 1, *new),
            })
            .collect();
        println!("AUDIT delivery {early} {rows:?}");
    }
}
