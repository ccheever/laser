use exact_game_core::{InputEvent, InputKind, Player};
use exact_game_replay::{
    first_divergence_against, Error as ReplayError, Frame, Probe, Recorder, Replay,
};
struct Trace {
    left: Replay,
    right: Replay,
    calls: Vec<[u64; 4]>,
}
impl Probe for Trace {
    fn range(&self) -> (Tick, Tick) {
        self.right.range()
    }
    fn cadence(&self) -> (u64, u64) {
        self.right.cadence()
    }
    fn ticks_folded(&self) -> u64 {
        self.right.ticks_folded()
    }
    fn ticks_stepped(&self) -> u64 {
        self.right.ticks_stepped()
    }
    fn frames(&self, t: Tick) -> Vec<Frame> {
        self.right.frames(t)
    }
    fn save(&mut self, t: Tick) -> Result<Vec<u8>, ReplayError> {
        let a = self.left.save(t)?;
        let b = self.right.save(t)?;
        let d = exact_game_core::first_difference(&a, &b).unwrap();
        let x = match d {
            None => 0,
            Some(p) if p.section == exact_game_core::Section::Input => 1,
            _ => 2,
        };
        self.calls.push([
            1,
            t.0,
            x,
            self.left.ticks_stepped() + self.right.ticks_stepped(),
        ]);
        Ok(b)
    }
    fn chain(&mut self, t: Tick) -> Result<u64, ReplayError> {
        let b = self.right.chain(t)?;
        self.calls.push([2, t.0, self.left.chain(t)?, b]);
        Ok(b)
    }
    fn fold(&mut self, t: Tick, prev: u64) -> Result<u64, ReplayError> {
        let b = self.right.fold(t, prev)?;
        self.calls.push([5, t.0, self.left.fold(t, prev)?, b]);
        Ok(b)
    }
}
fn quiet(n: u64, every: u64, change: u64, seed: u64) -> Capsule {
    let mut sim = Sim::new::<cases::Still>(1, seed, Identity::default()).unwrap();
    let mut recorder = Recorder::start(&sim, every).unwrap();
    for t in 0..n {
        if t == change {
            sim.input(InputEvent {
                at: Tick(t),
                player: Player(0),
                kind: InputKind::Arguments(exact_game_data::encode(&5u32)),
            })
            .unwrap();
        }
        sim.step(1);
        recorder.observe(&sim).unwrap();
    }
    recorder.finish().unwrap()
}
fn searches() {
    for (n, m, i, j, change, seed) in [
        (0, 0, 8, 8, 9, 9),
        (20, 21, 8, 8, 0, 9),
        (32, 32, 2, 4, 0, 9),
        (2000, 2000, 64, 64, 1234, 9),
        (2000, 2000, 64, 64, 5000, 10),
        (16, 16, 1, 1, 0, 9),
        (16, 16, 8, 8, 99, 9),
        (109, 109, 8, 8, 108, 9),
        (3, 3, 64, 64, 2, 9),
        (145, 145, 8, 8, 8, 9),
        (16, 16, 8, 8, 15, 9),
    ] {
        let a = quiet(n, i, u64::MAX, 9);
        let b = quiet(m, j, change, seed);
        let id = Identity::default();
        let open = |c| Replay::open::<cases::Still>(c, id).unwrap();
        let mut trace = Trace {
            left: open(&a),
            right: open(&b),
            calls: vec![],
        };
        let result = first_divergence_against::<cases::Still>(&a, &mut trace, id);
        let mut row = vec![n, m, i, j];
        row.extend(match result {
            Err(e) => [e.code()[1..].parse().unwrap(), 0, 0, 0, 0, 0],
            Ok(None) => [0; 6],
            Ok(Some(d)) => [
                7,
                d.tick.0,
                d.chain_comparisons,
                d.ticks_stepped,
                d.ticks_folded,
                d.frames.is_some() as u64,
            ],
        });
        row.extend(trace.calls.into_iter().flatten());
        vector(
            "search",
            &row.into_iter()
                .flat_map(u64::to_le_bytes)
                .collect::<Vec<_>>(),
        );
    }
}
