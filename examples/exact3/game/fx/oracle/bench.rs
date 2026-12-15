use std::{hint::black_box, time::Instant};
include!(concat!(env!("TMPDIR"), "/native/fx.rs"));
mod common {
    include!(concat!(env!("TMPDIR"), "/common.rs"));
}
fn division(id: usize) -> u64 {
    let mut checksum = 0u32;
    for x in 0..200000u32 {
        let (hi, lo, p, q) = black_box((x * 31, x * 47, 1 + x % 921600, x & 1 == 0));
        checksum ^= black_box(if id == 0 {
            exact_game_fx::definition::fx_div(hi, lo, x & 255, p, q)
        } else {
            ffi::fx_div(hi, lo, x & 255, p, q).unwrap()
        });
    }
    checksum.into()
}
fn frame(id: usize) -> u64 {
    let count = black_box(2880);
    black_box(if id == 0 {
        common::frame(count)
    } else {
        ffi::fx_frame_report(count).unwrap()
    })
}
fn main() {
    println!("workload,sample,first,rust_ns,k_ns,checksum,paired_peak_kib");
    for (name, run) in [
        ("division_200000", division as fn(usize) -> u64),
        ("frame_2880", frame),
    ] {
        for i in 0..10 {
            let mut ns = [0; 2];
            let mut sums = [0u64; 2];
            for id in [i % 2, 1 - i % 2] {
                let time = Instant::now();
                sums[id] = run(id);
                ns[id] = time.elapsed().as_nanos();
            }
            assert_eq!(sums[0], sums[1]);
            // Process high water for the pair, outside the timed interval.
            let rss = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
            let kib = rss
                .lines()
                .find(|line| line.starts_with("VmHWM"))
                .and_then(|line| line.split_whitespace().nth(1))
                .unwrap_or("");
            println!(
                "{name},{i},{},{},{},{},{kib}",
                ["rust", "k"][i % 2],
                ns[0],
                ns[1],
                sums[0]
            );
        }
    }
}
