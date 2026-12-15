#![allow(dead_code)]
mod stream;
mod vectors;
mod k {
    include!(env!("K_BINDINGS"));
}
mod adapter {
    include!("adapter/reverse.rs");
}
pub use exact_game_audio::*;
mod boundaries;
mod rows;
use std::{hint::black_box, time::Instant};
fn ring(i: usize, capacity: usize, input: &[f32]) {
    let mut rust = PcmReverseRing::new(capacity);
    let mut port = adapter::PcmReverseRing::new(capacity);
    println!("@export_abi\npub fn test_ga_ring_{i}() -> bool:\n\tfacets no_gc");
    println!("\tvar m: FixedArray[u32, 3]=fixed_new()\n\tvar p: FixedArray[f32, 64]=fixed_new()\n\tvar d: FixedArray[f32, 64]=fixed_new()\n\tvar s: FixedArray[f32, 64]=fixed_new()");
    println!(
        "\tif ga_ring_new(edit ring: m.as_mut_slice(), frames: {capacity})!={}: return false",
        rust.capacity_frames() * 8
    );
    assert_eq!(rust.capacity_frames(), port.capacity_frames());
    println!(
        "\tif ga_ring_capacity(m.as_slice())!={}: return false",
        rust.capacity_frames()
    );
    for (pass, src) in [input, &[42., -0., 5.][..], &[6., 7.][..]]
        .into_iter()
        .enumerate()
    {
        if pass == 2 {
            rust.clear();
            port.clear();
            println!("\tif ga_ring_clear(edit ring: m.as_mut_slice())!=0 or ga_ring_len(m.as_slice())!=0: return false");
        }
        for (j, x) in src.iter().enumerate() {
            println!("\ts[{j}]=f32_from_bits({})", x.to_bits());
        }
        rust.push_interleaved(src);
        port.push_interleaved(src);
        assert_eq!(rust.len_frames(), port.len_frames());
        println!("\tif ga_ring_push(edit ring: m.as_mut_slice(), edit pcm: p.as_mut_slice(), src: s.as_slice().take({}))!=0: return false",src.len());
        println!(
            "\tif ga_ring_len(m.as_slice())!={}: return false",
            rust.len_frames()
        );
        for (back, count) in [(0, 4), (1, 2), (0, 0), (capacity, 100), (0, 99)] {
            let v = rust.read_reversed(back, count);
            assert_eq!(v, port.read_reversed(back, count));
            println!("\tif ga_ring_read(ring: m.as_slice(), pcm: p.as_slice(), back: {back}, count: {count}, edit dst: d.as_mut_slice())!={}: return false",v.len()/2);
            for (j, x) in v.iter().enumerate() {
                println!("\tif f32_to_bits(d[{j}])!={}: return false", x.to_bits());
            }
        }
    }
    println!("\treturn true");
}
fn bench() {
    let input: Vec<_> = (0..2048).map(|i| i as f32).collect();
    let mut r = PcmReverseRing::new(1024);
    let mut p = adapter::PcmReverseRing::new(1024);
    r.push_interleaved(&input);
    p.push_interleaved(&input);
    assert_eq!(r.read_reversed(3, 768), p.read_reversed(3, 768));
    println!("reverse paired ns for 2000 push(1024) + read(3,768), Rust K");
    for round in 0..9 {
        let mut ns = [0; 2];
        for j in 0..2 {
            let arm = (round + j) % 2;
            let start = Instant::now();
            for _ in 0..2000 {
                if arm == 0 {
                    r.push_interleaved(black_box(&input));
                    black_box(r.read_reversed(3, 768));
                } else {
                    p.push_interleaved(black_box(&input));
                    black_box(p.read_reversed(3, 768));
                }
            }
            ns[arm] = start.elapsed().as_nanos();
        }
        assert_eq!(r.read_reversed(3, 768), p.read_reversed(3, 768));
        println!("{} {}", ns[0], ns[1]);
    }
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("bench") {
        return bench();
    }
    vectors::emit();
    let case = include_str!(concat!(env!("R"), "/src/reverse.rs"));
    let values = case
        .split("ring.push_interleaved(&[")
        .nth(1)
        .unwrap()
        .split("]);")
        .next()
        .unwrap();
    let samples: Vec<f32> = values
        .lines()
        .flat_map(|l| l.split("//").next().unwrap().split(','))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().unwrap())
        .collect();
    ring(0, 4, &samples);
    let mut seed = 983u32;
    for (i, cap) in [0, 1, 3, 9, 20].into_iter().enumerate() {
        let input: Vec<_> = (0..(i * 10 + 1))
            .map(|_| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                seed as f32
            })
            .collect();
        ring(i + 1, cap, &input);
    }
}
