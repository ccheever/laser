mod attempt {
    use exact_game_core::*;
    use exact_game_replay::{Frame, Rollback};
    include!("original_driver.rs");
    pub fn sample() {
        for kind in 0..3 {
            for target in [1, 10] {
                let mut d = driver(kind);
                d.advance([]).unwrap();
                d.advance([presses(1, target, 0..256)]).unwrap();
                let snapshot = d.sim().save();
                for _ in 0..2 {
                    let result = d.receive(presses(0, target, 256..257));
                    let code = super::status(&result);
                    assert_ne!(code, 0);
                    assert_eq!(snapshot, d.sim().save());
                    super::words(
                        "attempt",
                        &[
                            2,
                            2,
                            0,
                            2,
                            d.window(),
                            0,
                            1,
                            code,
                            code,
                            d.sim().tick().0,
                            d.frontier().0,
                            d.retained_frames(Tick(0)).unwrap().len() as u64,
                            0,
                        ],
                    );
                }
                let report = d.receive(pause(0, 0, false)).unwrap();
                super::words(
                    "attempt",
                    &[
                        2,
                        2,
                        0,
                        2,
                        d.window(),
                        0,
                        2,
                        0,
                        0,
                        d.sim().tick().0,
                        d.frontier().0,
                        d.retained_frames(Tick(0)).unwrap().len() as u64,
                        report.resimulated_ticks,
                    ],
                );
            }
            let mut d = driver(kind);
            d.advance([]).unwrap();
            d.advance([]).unwrap();
            let report = d.receive(pause(0, 1, true)).unwrap();
            super::words(
                "attempt",
                &[
                    2,
                    2,
                    0,
                    2,
                    d.window(),
                    0,
                    1,
                    0,
                    0,
                    d.sim().tick().0,
                    d.frontier().0,
                    1,
                    report.resimulated_ticks,
                ],
            );
            for _ in 0..8 {
                let next = d.frontier();
                let clock = d.sim().tick().0;
                let result = d.advance([]);
                super::words(
                    "attempt",
                    &[
                        clock,
                        next.0,
                        next.0,
                        next.0 + 1,
                        d.window(),
                        1,
                        clock,
                        0,
                        super::status(&result),
                        d.sim().tick().0,
                        d.frontier().0,
                        u64::from(d.retained_frames(next).is_some()),
                        0,
                    ],
                );
            }
            let tick = d.sim().tick().0;
            let frontier = d.frontier().0;
            let report = d.receive(pause(1, 1, false)).unwrap();
            super::words(
                "attempt",
                &[
                    tick,
                    frontier,
                    1,
                    frontier,
                    d.window(),
                    0,
                    frontier,
                    0,
                    0,
                    d.sim().tick().0,
                    d.frontier().0,
                    1,
                    report.resimulated_ticks,
                ],
            );
        }
    }
}
