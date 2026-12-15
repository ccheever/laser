use exact_game_core::sampling;
use std::{hint::black_box, time::Instant};
include!(env!("MOTION_ABI"));
fn main() {
    let rows = std::fs::read("sample.bin").unwrap();
    let input: Vec<[u32; 16]> = rows
        .chunks_exact(64)
        .map(|r| {
            std::array::from_fn(|i| u32::from_le_bytes(r[i * 4..i * 4 + 4].try_into().unwrap()))
        })
        .collect();
    let k = std::env::args().nth(1).unwrap() == "k";
    let start = Instant::now();
    let mut sum = 0u64;
    for _ in 0..64 {
        for r in black_box(&input) {
            let at = f32::from_bits(r[2]);
            let f = if k {
                ffi::gc_sampling_exact_track_fraction(
                    r[0],
                    r[1],
                    at,
                    r[3],
                    r[4],
                    r[5],
                    r[6],
                    r[7],
                    r[8] != 0,
                )
                .unwrap()
            } else {
                sampling::exact_track_fraction(
                    r[0],
                    r[1],
                    at,
                    r[3],
                    r[4],
                    r[5],
                    r[6],
                    r[7],
                    r[8] != 0,
                )
            };
            sum += u64::from(f.to_bits());
        }
    }
    let elapsed = start.elapsed().as_nanos();
    assert_eq!(
        sum,
        64 * input.iter().map(|r| u64::from(r[13])).sum::<u64>()
    );
    println!("{elapsed} {sum}");
}
