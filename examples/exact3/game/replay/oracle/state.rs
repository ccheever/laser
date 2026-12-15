use exact_game_replay::{History, Policy, Rollback, Sink, Supply};
fn words(kind: &str, row: &[u64]) {
    vector(
        kind,
        &row.iter()
            .copied()
            .flat_map(u64::to_le_bytes)
            .collect::<Vec<_>>(),
    );
}
fn status<T>(r: &Result<T, ReplayError>) -> u64 {
    r.as_ref()
        .err()
        .map_or(0, |e| e.code()[1..].parse().unwrap())
}
fn still() -> Sim {
    Sim::new::<cases::Still>(1, 9, Identity::default()).unwrap()
}
fn press(t: u64) -> InputEvent {
    InputEvent {
        at: Tick(t),
        player: Player(3),
        kind: InputKind::Pressed("jump".into()),
    }
}
fn state() {
    for (every, spacing) in [(1, 0), (8, 0), (8, 16), (63, 0), (64, 64)] {
        let mut prev = 0;
        for end in 0..=66 {
            let mut sim = still();
            let mut rec = Recorder::start(&sim, every).unwrap();
            rec.checkpoints_every(spacing);
            for t in 0..end {
                if t % 7 == 0 {
                    sim.input(press(t)).unwrap();
                }
                sim.step(1);
                rec.observe(&sim).unwrap();
            }
            let cap = rec.finish().unwrap();
            let len = cap.encode().len() as u64;
            if end > 0 {
                let rec = cap.records().last().filter(|r| r.tick == Tick(end - 1));
                let f = rec.map_or(0, |r| {
                    r.frames
                        .iter()
                        .map(|f| {
                            19 + f
                                .events()
                                .iter()
                                .map(|e| exact_game_data::encode(e).len() as u64)
                                .sum::<u64>()
                        })
                        .sum()
                });
                words(
                    "grow",
                    &[
                        end,
                        every,
                        spacing,
                        prev,
                        f,
                        sim.save().len() as u64,
                        len,
                        rec.is_some() as u64,
                        rec.is_some_and(|r| r.hash.is_some()) as u64,
                    ],
                );
            }
            prev = len;
        }
    }
    let c = quiet(8, 2, 2, 9);
    for target in [0, 1, 2, 4, 8, 9, 99, u64::MAX] {
        let mut play = Replay::open::<cases::Still>(&c, Identity::default()).unwrap();
        play.step_to(Tick(4)).unwrap();
        let a = status(&play.step_to(Tick(target)));
        let b = status(&play.step_to(Tick(8)));
        let z = play.sim().tick().0;
        let retry = status(&play.seek(Tick(2)));
        words("request", &[target, a, b, z, retry, play.sim().tick().0]);
    }
    for policy in [
        Policy::History,
        Policy::Claim { pause: None },
        Policy::Rolling { every: 64 },
    ] {
        let mut sim = still();
        let mut rec = Recorder::under(&sim, policy).unwrap();
        let id = match policy {
            Policy::History => 1,
            Policy::Claim { .. } => 2,
            _ => 3,
        };
        for (k, kind) in [
            (
                6,
                InputKind::Content {
                    resource: 7,
                    digest: 9,
                },
            ),
            (4, InputKind::Arguments(exact_game_data::encode(&5u32))),
            (0, press(0).kind),
        ] {
            let result = rec.input(&mut sim, InputEvent { kind, ..press(0) });
            words("policy", &[id, k, status(&result)]);
        }
    }
    let mut sim = still();
    let mut supply = Supply::new(c, &sim).unwrap();
    for t in 0..=8 {
        let live = status(&supply.input(&mut sim, press(t)));
        let before = status(&supply.before(&mut sim));
        let again = status(&supply.before(&mut sim));
        words("supply", &[t, live, before, again]);
        if t < 8 {
            sim.step(1);
            supply.after(&mut sim).unwrap();
        }
    }
    for size in [0, 1, 2, 3, 8, 17] {
        let data = (0..size).collect::<Vec<u8>>();
        for at in [0, 1, 2, 8, u64::MAX] {
            let mut dst = [99; 8];
            let n = Sink::read(&mut data.clone(), at, &mut dst).unwrap();
            words(
                "sink",
                &[size as u64, at, n as u64, u64::from_le_bytes(dst)],
            );
        }
    }
    for sink in [false, true] {
        let mut s = still();
        let storage = sink.then(|| Box::new(Vec::<u8>::new()) as Box<dyn Sink>);
        let mut h = History::start(&mut s, storage).unwrap();
        for t in 0..3 {
            let old = h.held();
            let event = InputEvent {
                kind: InputKind::Message(exact_game_core::Inbound {
                    topic: "load".into(),
                    payload: vec![1; 600000],
                }),
                ..press(t)
            };
            let bytes = exact_game_data::encode(&event).len();
            h.input(&mut s, event).unwrap();
            h.before(&mut s).unwrap();
            s.step(1);
            let result = h.after(&mut s);
            let held = h.held();
            words(
                "spill",
                &[
                    sink as u64,
                    t,
                    old.archive as u64,
                    old.spilled,
                    held.archive as u64,
                    held.spilled,
                    status(&result),
                    bytes as u64,
                ],
            );
        }
    }
    rollback();
}
fn rollback() {
    for window in [1, 2, 8] {
        let mut d = Rollback::with_window(still(), window);
        for tick in 0..12 {
            let n = (0..=tick)
                .filter(|t| d.retained_frames(Tick(*t)).is_some())
                .count() as u64;
            let oldest = (0..=tick)
                .find(|t| d.checkpoint(Tick(*t)).is_some())
                .unwrap();
            let result = d.advance([]);
            let after = (0..=tick + 1)
                .filter(|t| d.retained_frames(Tick(*t)).is_some())
                .count() as u64;
            let first = (0..=tick + 1)
                .find(|t| d.checkpoint(Tick(*t)).is_some())
                .unwrap();
            words(
                "window",
                &[
                    window,
                    tick,
                    n,
                    oldest,
                    status(&result),
                    after,
                    first,
                    d.frontier().0,
                ],
            );
        }
        for t in [0, 13, 11, 10, 12] {
            let oldest = (0..=12).find(|t| d.checkpoint(Tick(*t)).is_some()).unwrap();
            let retained = d.retained_frames(Tick(t)).is_some();
            let n = (0..=12)
                .filter(|t| d.retained_frames(Tick(*t)).is_some())
                .count();
            let result = d.receive(Frame::Player {
                tick: Tick(t),
                ordinal: 0,
                player: Player(3),
                events: vec![press(t)],
            });
            words(
                "receive",
                &[
                    window,
                    t,
                    n as u64,
                    oldest,
                    retained as u64,
                    status(&result),
                ],
            );
        }
    }
}
