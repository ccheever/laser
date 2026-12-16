mod generated;
mod geometry;
mod queue;
mod record;
include!(env!("GH_BINDINGS"));
use exact_game_host::*;
use std::hint::black_box;

fn next(seed: &mut u64) -> u64 {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *seed
}
fn placement(b: u64, hz: u32, k: u32, t: u64) -> u32 {
    place(HostTime(b), hz.try_into().unwrap(), k as u8, HostTime(t))
        .map_or(0, |p| u32::from(p.offset) | (u32::from(p.clamped) << 8))
}
fn workload(mode: &str) {
    let n = if mode == "diff" { 100000 } else { 2000000 };
    let mut seed = 0x5ac1;
    let mut sum = 0u64;
    let start = std::time::Instant::now();
    for i in 0..n {
        let b = next(&mut seed);
        let hz = match i % 5 {
            0 => 60,
            1 => 90,
            2 => 120,
            3 => u32::MAX,
            _ => (next(&mut seed) as u32).max(1),
        };
        let k = (next(&mut seed) >> 32) as u32 & 255;
        let t = match i % 4 {
            0 => next(&mut seed),
            1 => 0,
            2 => b.saturating_sub(next(&mut seed) % 1000000000),
            _ => b.saturating_sub(u64::from(k) * 1000000000 / u64::from(hz)),
        };
        let result = if mode == "rust" {
            placement(b, hz, k, t)
        } else {
            ffi::gh_place(b, hz, k, t).unwrap()
        };
        if mode == "diff" {
            assert_eq!(result, placement(b, hz, k, t));
        }
        sum = sum
            .wrapping_mul(31)
            .wrapping_add(u64::from(black_box(result)));
    }
    println!("{mode} {n} {sum} {}", start.elapsed().as_nanos());
}
fn main() {
    let mode = std::env::args().nth(1).unwrap_or("diff".into());
    if mode == "diff" {
        for k in 0..=4 {
            for s in 0..=61 {
                assert_eq!(
                    ffi::gh_place(60, 100000000, k, s).unwrap(),
                    placement(60, 100000000, k, s)
                );
            }
        }
        println!("310 interval fixtures");
        let audio = ffi::gh_audio_limits().unwrap();
        assert_eq!(
            [
                audio.world,
                audio.hidden,
                audio.interrupted,
                audio.os_audio,
                audio.min_hz,
                audio.max_hz
            ],
            [
                PAUSE_WORLD,
                PAUSE_HIDDEN,
                PAUSE_INTERRUPTED,
                PAUSE_OS_AUDIO,
                MIN_AUDIO_SAMPLE_RATE,
                MAX_AUDIO_SAMPLE_RATE
            ]
        );
        geometry::compare();
        geometry::special_values();
        generated::compare();
        queue::compare();
        record::compare();
    }
    workload(&mode);
}
