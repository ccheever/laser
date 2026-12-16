#![allow(dead_code, unused_imports)]
use exact_game_core::{data, Data, Entity, Tick};
use std::hint::black_box;

mod sim {
    pub use exact_game_core::Lifetime;
}
mod detached {
    include!(env!("GC_DETACHED"));
}
mod pending {
    include!(env!("GC_PENDING"));
}
mod gc {
    include!(env!("GC_ABI"));
}
#[path = "outbox.rs"]
mod reference;
impl reference::Outbox {
    fn digest(&self) -> u64 {
        self.digest
    }
}
mod adapter {
    use super::reference;
    use crate::{data, Data, Entity, Tick};
    use data::DecodeError;
    use reference::{Cue, CueKey, CueKind, Message};
    include!(env!("GC_CAPS"));
    include!(env!("GC_ADAPTER"));
}

macro_rules! workload {
    ($module:ident) => {{
        let mut state = $module::Outbox::default();
        for i in 0..8000u32 {
            let source = Some(Entity {
                index: i % 1024,
                generation: i % 3,
            });
            let body = i.to_le_bytes().to_vec();
            let key = state.cue((Tick(1), 35, source), body, ((false, false), &mut 0));
            black_box(key);
        }
        let (_, cues) = state.take(2);
        let mut sum = state.digest();
        for c in &cues {
            sum = sum.wrapping_mul(0x100000001b3)
                ^ (c.key.n as u64)
                ^ (c.key.source.unwrap().index as u64)
                ^ u64::from(u32::from_le_bytes(c.payload.as_slice().try_into().unwrap()));
        }
        (cues.len(), state.digest(), sum)
    }};
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("compare") {
        differential();
        return;
    }
    let k = std::env::args().nth(1).unwrap() == "k";
    let run = || {
        if k {
            workload!(adapter)
        } else {
            workload!(reference)
        }
    };
    let expected = run();
    assert_eq!(expected.0, 8000);
    let start = std::time::Instant::now();
    for _ in 0..8 {
        assert_eq!(black_box(run()), expected);
    }
    let ns = start.elapsed().as_nanos();
    println!("{ns} {} {} {}", expected.0, expected.1, expected.2);
}

// Exercise one million interleaved operations on the unmodified Rust
// outbox and the native K session. Check state at every transfer.
fn differential() {
    let mut seed = 0x387a_024f_b993_601bu64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut a = reference::Outbox::default();
    let mut b = adapter::Outbox::default();
    let mut steps = (0, 0);
    let mut ticks = 0;
    let mut counts = [0usize; 6];
    for i in 0..1_000_000 {
        let x = next();
        if x % 31 == 0 {
            ticks += 1;
        }
        let t = Tick(ticks);
        let cut = ticks.saturating_sub((x >> 16) % 3) + ((x >> 41) & 1);
        let payload = next().to_le_bytes()[..(x % 9) as usize].to_vec();
        match x % 128 {
            0 => {
                counts[0] += 1;
                a = a.clone();
                b = b.clone();
            }
            1 => {
                counts[1] += 1;
                let m = data::encode(&a.messages);
                let c = data::encode(&a.cues);
                b.open(&m, &c, a.digest).unwrap();
                a = a.clone();
            }
            2..=6 => {
                counts[2] += 1;
                assert_eq!(a.take(cut), b.take(cut), "take {i}");
            }
            7..=10 => {
                counts[3] += 1;
                a.discard(cut);
                b.discard(cut);
            }
            11..=30 => {
                counts[4] += 1;
                let m = reference::Message {
                    tick: t,
                    topic: ["", "a", "水", "🚲"][(x >> 12) as usize % 4].into(),
                    payload,
                };
                a.message(m.clone());
                b.message(m);
            }
            _ => {
                counts[5] += 1;
                let source = match (x >> 28) % 4 {
                    0 => None,
                    1 => Some(Entity {
                        index: u32::MAX,
                        generation: u32::MAX,
                    }),
                    _ => Some(Entity {
                        index: (x >> 32) as u32 % 6,
                        generation: (x >> 56) as u32 % 3,
                    }),
                };
                let id = (t, (x >> 15) % 5, source);
                let flags = ((x >> 32) % 17 == 0, x >> 63 != 0);
                let key = a.cue(id, payload.clone(), (flags, &mut steps.0));
                assert_eq!(key, b.cue(id, payload, (flags, &mut steps.1)), "cue {i}");
                assert_eq!(steps.0, steps.1, "steps {i}");
            }
        }
        assert_eq!(a.digest, b.digest(), "digest {i}");
        if x % 128 <= 10 || i == 999999 {
            assert_eq!(a.messages, b.messages(), "messages {i}");
            assert_eq!(a.cues, b.cues(), "cues {i}");
        }
    }
    println!("owner {counts:?}");
}
