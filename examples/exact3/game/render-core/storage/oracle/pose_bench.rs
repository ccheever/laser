#![allow(dead_code, unused_imports)]
use std::hint::black_box;
use std::time::Instant;
mod adapted;
mod mirror;
mod rc_native {
    include!("abi/storage.rs");
}
mod producer {
    #[derive(Clone, Copy, Eq, PartialEq)]
    pub struct PoseRange {
        pub first: u32,
        pub owner: u32,
        pub renderer: u64,
        pub len: u32,
        pub generation: u32,
    }
}
mod refusal {
    pub fn pose_generations() -> ! {
        panic!("exhausted pose generations")
    }
}
mod records {
    pub type Users = exact_game_core::data::KeyMap<crate::stock::ScopeKey, u32>;
}
mod compact;
mod pose_all;
mod pose_k;
mod stock;

fn main() {
    eprintln!(
        "size (runs, poses) stock={:?} compact={:?} K={:?} all={:?}",
        stock::size(),
        compact::size(),
        pose_k::size(),
        pose_all::size()
    );
    let arms: [fn(bool) -> u64; 5] = [
        stock::measure,
        compact::measure,
        pose_k::measure,
        pose_all::measure,
        stock::measure,
    ];
    for fragmented in [true, false] {
        let name = if fragmented {
            "fragmented"
        } else {
            "settlement"
        };
        let expected = arms[0](fragmented);
        println!(
            "round,first,shipping_ns,compact_ns,k_ns,integrated_ns,control_ns,checksum,workload"
        );
        for r in 0..24 {
            let mut times = [0; 5];
            for j in 0..5 {
                let arm = (r + j) % 5;
                let start = Instant::now();
                let value = black_box(arms[arm])(fragmented);
                times[arm] = start.elapsed().as_nanos();
                assert_eq!(value, expected);
            }
            if r >= 3 {
                println!(
                    "{},{},{},{},{},{},{},{},{}",
                    r - 3,
                    r % 5,
                    times[0],
                    times[1],
                    times[2],
                    times[3],
                    times[4],
                    expected,
                    name
                );
            }
        }
    }
}
