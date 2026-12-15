#![allow(dead_code, unused_imports)]
mod k {
    include!(concat!(env!("SNAPSHOT_ABI"), "/snapshot_index.rs"));
}
use std::{hint::black_box, time::Instant};

fn main() {
    let nodes = 128usize;
    let mut rows = vec![];
    for i in 0..nodes as u32 {
        rows.extend([0, i, i / 8, 0, ((i ^ 13) * 3) % 7, 0]);
    }
    let mut offsets = vec![0u32; nodes + 2];
    let mut each = vec![0u32; nodes];
    let mut ids = vec![0u32; nodes];
    let mut rust = vec![Vec::<(u32, u32)>::new(); nodes + 1];
    for bucket in &mut rust {
        bucket.reserve(8);
    }
    let mut expected = Vec::with_capacity(nodes);
    println!("stable children, 128 nodes, 4000 calls, borrowed storage, ns");
    println!(
        "K table bytes {}, Rust table bytes {}",
        4 * (offsets.len() + each.len() + ids.len()),
        rust.iter()
            .map(|b| b.capacity() * 8 + std::mem::size_of_val(b))
            .sum::<usize>()
    );
    for pair in 0..10 {
        let mut times = [0u128; 2];
        for side in [pair % 2, 1 - pair % 2] {
            let start = Instant::now();
            for _ in 0..4000 {
                if side == 0 {
                    for b in &mut rust {
                        b.clear();
                    }
                    for item in black_box(&rows).chunks_exact(6) {
                        rust[item[2] as usize].push((item[4], item[1]));
                    }
                    for b in &mut rust {
                        b.sort_by_key(|v| v.0);
                    }
                    black_box(&rust);
                } else {
                    assert_eq!(
                        k::ce_plan_index_new(
                            black_box(&rows),
                            nodes as u32,
                            0,
                            &mut offsets,
                            &mut each,
                            &mut ids
                        )
                        .unwrap(),
                        0
                    );
                    black_box((&offsets, &ids, &each));
                }
            }
            times[side] = start.elapsed().as_nanos();
        }
        expected.clear();
        for (i, b) in rust.iter().enumerate() {
            assert_eq!(offsets[i] as usize, expected.len());
            expected.extend(b.iter().map(|v| v.1));
        }
        assert_eq!(ids, expected);
        assert_eq!(offsets[nodes + 1] as usize, nodes);
        assert!(each.iter().all(|v| *v == 0));
        println!("pair {pair} Rust {} K {}", times[0], times[1]);
    }
}
