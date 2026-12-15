use std::io::Write;
#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Playing,
    Reveal,
    Results,
}
struct Level {
    phase: Phase,
    position: u32,
    elapsed_ns: u64,
    splits: Vec<u64>,
}
struct Message {
    topic: String,
    n: u64,
    valid: bool,
}
impl Message {
    fn value<T: From<u64>>(&self) -> Option<T> {
        (self.topic == "elapsed" && self.valid).then(|| T::from(self.n))
    }
}
struct Messages(Vec<Message>);
impl Messages {
    fn messages(&self) -> &[Message] {
        &self.0
    }
}
struct Actor {
    x: u32,
    coins: u32,
}
struct Buttons(bool, bool);
impl Buttons {
    fn held(&self, key: &str) -> bool {
        assert_eq!(key, "walk");
        self.0
    }
    fn pressed(&self, key: &str) -> bool {
        assert_eq!(key, "collect");
        self.1
    }
}
include!("scripts_level.rs");
pub fn record(w: &mut impl Write) {
    for x in [0, 19, u32::MAX] {
        for walk in [true, false] {
            for collect in [false, true] {
                let mut a = Actor { x, coins: x };
                update(&mut a, Buttons(walk, collect));
                writeln!(
                    w,
                    "check walk {} {x} {x} {walk} {collect}",
                    a.x as u64 | ((a.coins as u64) << 32)
                )
                .unwrap();
            }
        }
    }
    for code in [0, 49, 124, u16::MAX] {
        let id = match key(code) {
            Some("Space") => 1,
            Some("ArrowRight") => 2,
            None => 0,
            _ => panic!(),
        };
        writeln!(w, "check key {id} {code}").unwrap();
    }
    use std::panic::{catch_unwind, AssertUnwindSafe};
    for sampled in [false, true] {
        for playing in [false, true] {
            for (initial, previous, now) in [
                (7, 0, 750000000),
                (0, 1, 0),
                (1, 1, 1),
                (u64::MAX, 1, 0),
                (u64::MAX - 1, 0, 1),
                (u64::MAX, 0, 1),
            ] {
                let mut pending = initial;
                let result = catch_unwind(AssertUnwindSafe(|| {
                    if sampled && playing {
                        charge(&mut pending, now, previous);
                    }
                }));
                let error = match result {
                    Ok(()) => 0,
                    Err(e) => {
                        let reason = e
                            .downcast_ref::<&str>()
                            .copied()
                            .or_else(|| e.downcast_ref::<String>().map(String::as_str))
                            .unwrap();
                        if reason.contains("subtract") {
                            1
                        } else {
                            assert!(reason.contains("add"));
                            2
                        }
                    }
                };
                writeln!(
                    w,
                    "pending {pending} {error} {initial} {previous} {now} {sampled} {playing}"
                )
                .unwrap();
            }
        }
    }
    for position in [8, 9, 10, u32::MAX - 1, u32::MAX] {
        for (start, delta, valid) in [
            (u64::MAX - 1, 1, true),
            (u64::MAX, 1, true),
            (u64::MAX, 1, false),
        ] {
            let mut level = Level {
                phase: Phase::Playing,
                position,
                elapsed_ns: start,
                splits: vec![],
            };
            let input = Messages(vec![Message {
                topic: "elapsed".into(),
                n: delta,
                valid,
            }]);
            let code = match catch_unwind(AssertUnwindSafe(|| tick(&mut level, &input))) {
                Ok(()) => 0,
                Err(e) => {
                    let reason = e
                        .downcast_ref::<&str>()
                        .copied()
                        .or_else(|| e.downcast_ref::<String>().map(String::as_str))
                        .unwrap();
                    if reason.contains("add") {
                        u32::MAX - 1
                    } else {
                        assert!(reason.contains("unwrap"));
                        u32::MAX - 2
                    }
                }
            };
            writeln!(
                w,
                "level_limit {position} {start} {delta} {valid} {code} {} {}",
                level.position, level.elapsed_ns
            )
            .unwrap();
        }
    }
    for phase in [Phase::Playing, Phase::Reveal, Phase::Results] {
        for seq in [
            vec![],
            vec![2, 1],
            vec![3, 1],
            vec![1, 4],
            vec![5],
            vec![1, 6],
            vec![1, 1, 2, 3, 4, 5, 4],
        ] {
            let mut level = Level {
                phase,
                position: 8,
                elapsed_ns: 31,
                splits: vec![],
            };
            let topics = [
                "",
                "elapsed",
                "last-pickup",
                "gate-open",
                "enter-exit",
                "next",
                "restart",
            ];
            let input = Messages(
                seq.iter()
                    .map(|&i| Message {
                        topic: topics[i].into(),
                        n: 19,
                        valid: true,
                    })
                    .collect(),
            );
            tick(&mut level, &input);
            write!(
                w,
                "level {} {} {} {} {}",
                phase as u32,
                level.phase as u32,
                level.position,
                level.elapsed_ns,
                seq.len()
            )
            .unwrap();
            for i in seq {
                write!(w, " {i}").unwrap();
            }
            for n in level.splits {
                write!(w, " {n}").unwrap();
            }
            writeln!(w).unwrap();
        }
    }
}
