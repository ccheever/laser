use exact_layout::LayoutUnit;
use std::{hint::black_box, time::Instant};
mod tracks {
    include!(env!("TRACKS_RS"));
}
mod binding {
    include!(env!("GD_BINDINGS"));
}
use binding::ffi as k;

fn limbs(v: i128) -> k::GdWide {
    k::GdWide {
        lo: v as u64,
        hi: (v >> 64) as i64,
    }
}

fn workload<const NATIVE: bool>(rows: u32) -> (u64, u64) {
    let weights: [i128; 64] =
        std::array::from_fn(|i| (1 + ((i * 37) % 13) as i128) * (tracks::ONE_FR / 4));
    let total = weights.iter().sum::<i128>();
    let start = Instant::now();
    let mut checksum = 0u64;
    for row in 0..rows {
        let space = black_box(41600 + (row % 129) as i64);
        let mut r = tracks::FrRemainder::default();
        let mut rem = k::GdFrRemainder::default();
        if NATIVE {
            rem = k::gd_fr_remainder_default().unwrap();
        }
        for (i, &w) in weights.iter().enumerate() {
            let base = if i % 7 == 0 { 800 } else { 0 };
            let raw = if NATIVE {
                k::gd_fr_remainder_expand(&mut rem, space, limbs(total), limbs(w), base).unwrap()
            } else {
                r.expand(space, total, w, LayoutUnit::from_raw(base)).raw()
            };
            checksum = checksum.rotate_left(5) ^ black_box(raw as u64);
        }
    }
    (start.elapsed().as_nanos() as u64, checksum)
}
fn main() {
    let mode = std::env::args().nth(1).unwrap();
    if mode == "verify" {
        for row in 0..129 {
            let mut r = tracks::FrRemainder::default();
            let mut rem = k::gd_fr_remainder_default().unwrap();
            let weights: [i128; 64] =
                std::array::from_fn(|i| (1 + ((i * 37) % 13) as i128) * (tracks::ONE_FR / 4));
            let total = weights.iter().sum();
            for (i, &w) in weights.iter().enumerate() {
                let base = if i % 7 == 0 { 800 } else { 0 };
                let got =
                    k::gd_fr_remainder_expand(&mut rem, 41600 + row, limbs(total), limbs(w), base)
                        .unwrap();
                assert_eq!(
                    r.expand(41600 + row, total, w, LayoutUnit::from_raw(base))
                        .raw(),
                    got
                );
            }
        }
        println!(
            "{} {}",
            size_of::<tracks::FrRemainder>(),
            size_of::<k::GdFrRemainder>()
        );
        return;
    }
    let f = if mode == "rust" {
        workload::<false>
    } else {
        workload::<true>
    };
    black_box(f(500));
    let (elapsed, checksum) = f(8192);
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let rss = status
        .lines()
        .find(|line| line.starts_with("VmHWM:"))
        .and_then(|line| line.split_whitespace().nth(1))
        .unwrap_or("0");
    println!("{elapsed} {checksum} {rss}");
}
