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
}
impl Message {
    fn value<T: From<u64>>(&self) -> Option<T> {
        Some(T::from(self.n))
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
    for sampled in [false, true] {
        for playing in [false, true] {
            let mut pending = 7u64;
            if sampled && playing {
                charge(&mut pending, 750000000, 0)
            }
            writeln!(
                w,
                "check pending {pending} 7 0 750000000 {sampled} {playing}"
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
