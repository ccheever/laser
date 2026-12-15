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
    println!("workload,sample,first,rust_ns,k_ns,checksum");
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
            println!(
                "{name},{i},{},{},{},{}",
                ["rust", "k"][i % 2],
                ns[0],
                ns[1],
                sums[0]
            );
        }
    }
    for n in [1000, 5000, 10000] {
        reversed(n);
    }
}

// Build inputs outside the timer. Measure the public Rust call and the
// native K entry for the same reversed ranking, including budget cutoff.
fn reversed(n: u32) {
    use exact_game_core::{Entity, Owner};
    use exact_game_fx::{admit, Candidate};
    let mut words = Vec::new();
    let mut rows = Vec::new();
    for index in (1..=n).rev() {
        words.extend([0, index, 0, 0, 0, 0, 1, 0]);
        rows.push(Candidate {
            owner: Owner::Entity(Entity {
                index,
                generation: 0,
            }),
            part: 0,
            slots: 1,
            rings: 0,
        });
    }
    let mut order = vec![0; rows.len()];
    for i in 0..10 {
        let mut rust = rows.clone();
        let mut ns = [0; 2];
        let mut mask = Vec::new();
        let mut accepted = 0;
        for id in [i % 2, 1 - i % 2] {
            let time = Instant::now();
            if id == 0 {
                mask = black_box(admit(black_box(&mut rust), n / 2, 0));
            } else {
                accepted = black_box(
                    ffi::fx_admission(black_box(&words), &[], n / 2, 0, &mut order).unwrap(),
                );
            }
            ns[id] = time.elapsed().as_nanos();
        }
        let mut checksum = u64::from(accepted);
        for (j, &idx) in order.iter().enumerate() {
            assert_eq!(rust[j].owner, rows[idx as usize].owner);
            assert_eq!(mask[j], j < accepted as usize);
            checksum = checksum.wrapping_mul(31).wrapping_add(idx.into());
        }
        println!(
            "reversed_{n},{i},{},{},{},{checksum}",
            ["rust", "k"][i % 2],
            ns[0],
            ns[1]
        );
    }
}
