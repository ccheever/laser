include!(concat!(env!("K_ABI"), "/joined.rs"));
use std::{hint::black_box, time::Instant};
fn main() {
    let rows: Vec<_> = include_str!("extents.txt")
        .lines()
        .map(|line| {
            let (digits, end) = line.split_once(' ').unwrap();
            let mut words = vec![0u32; digits.len() * 11];
            for (i, k) in digits.bytes().enumerate() {
                words[i * 11] = (k - 48) as u32;
            }
            (words, end.parse::<u32>().unwrap())
        })
        .collect();
    for round in 0..9 {
        for k in [round % 2 == 0, round % 2 != 0] {
            let start = Instant::now();
            let mut checksum = 0u64;
            for _ in 0..500 {
                for (ts, end) in &rows {
                    let ts = black_box(ts.as_slice());
                    let found = if k {
                        cs_view_end(ts, (ts.len() / 11) as u32).unwrap()
                    } else {
                        ts.chunks_exact(11)
                            .rposition(|t| !matches!(t[0], 6..=9))
                            .map_or(u32::MAX, |i| i as u32)
                    };
                    assert_eq!(found, *end);
                    checksum += found as u64;
                }
            }
            println!(
                "{round} {} {} {checksum}",
                if k { "K" } else { "Rust" },
                start.elapsed().as_nanos()
            );
        }
    }
    let mem = std::fs::read_to_string("/proc/self/status").unwrap();
    println!(
        "{}",
        mem.lines().find(|line| line.starts_with("VmHWM")).unwrap()
    );
}
