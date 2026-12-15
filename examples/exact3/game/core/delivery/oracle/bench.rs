#![allow(dead_code, unused_imports)]
use exact_game_core::{data, Data, Entity, Tick};
use std::hint::black_box;

mod sim {
    pub use exact_game_core::Lifetime;
}
mod gc {
    include!(env!("GC_ABI"));
}
#[path = "outbox.rs"]
mod reference;
mod adapter {
    use super::reference;
    use crate::{data, Data, Entity, Tick};
    use data::DecodeError;
    use reference::{Cue, CueKey, CueKind, Message};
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
        let mut sum = state.digest;
        for c in &cues {
            sum = sum.wrapping_mul(0x100000001b3)
                ^ (c.key.n as u64)
                ^ (c.key.source.unwrap().index as u64)
                ^ u64::from(u32::from_le_bytes(c.payload.as_slice().try_into().unwrap()));
        }
        (cues.len(), state.digest, sum)
    }};
}

fn main() {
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
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let rss = status
        .lines()
        .find(|line| line.starts_with("VmHWM:"))
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap();
    println!("{ns} {rss} {} {} {}", expected.0, expected.1, expected.2);
}
