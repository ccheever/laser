use std::{collections::BTreeSet, hint::black_box, time::Instant};
mod ah_k {
    include!(concat!(env!("AH_ABI"), "/hybrid.rs"));
}
#[allow(dead_code)]
mod banks {
    use super::ah_k as k;
    include!(concat!(env!("AH_SRC"), "/adapter/stores.rs"));
}

fn rust(events: &[u32]) -> u64 {
    let mut values = BTreeSet::<u32>::new();
    let mut sum = 0u64;
    for (i, event) in events.iter().enumerate() {
        let id = event & 255;
        let change = if event & 256 == 0 {
            values.insert(id)
        } else {
            values.remove(&id)
        };
        sum += change as u64 + values.contains(&(event >> 24)) as u64;
        if i % 64 == 63 {
            for value in &values {
                sum = sum.rotate_left(1) ^ *value as u64;
            }
        }
    }
    sum
}

fn laser(events: &[u32]) -> u64 {
    let mut values = banks::Members::default();
    let mut sum = 0u64;
    for (i, event) in events.iter().enumerate() {
        let id = event & 255;
        let change = if event & 256 == 0 {
            values.insert(id)
        } else {
            values.remove(&id)
        };
        sum += change as u64 + values.contains(&(event >> 24)) as u64;
        if i % 64 == 63 {
            for value in values.iter() {
                sum = sum.rotate_left(1) ^ value as u64;
            }
        }
    }
    sum
}

fn main() {
    let mut x = 0x5da2e974u32;
    let events: Vec<_> = (0..200_000)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            x
        })
        .collect();
    let expected = rust(&events);
    assert_eq!(laser(&events), expected);
    println!("pair\tarm\tns\tdigest");
    for pair in 1..=9 {
        for turn in 0..2 {
            let (arm, run): (&str, fn(&[u32]) -> u64) = if (pair + turn) % 2 == 0 {
                ("rust", rust)
            } else {
                ("adapter", laser)
            };
            let before = Instant::now();
            let digest = black_box(run(black_box(&events)));
            let elapsed = before.elapsed().as_nanos();
            assert_eq!(digest, expected);
            println!("{pair}\t{arm}\t{elapsed}\t{digest}");
        }
    }
}
