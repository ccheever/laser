// Same pre-built preorder and query stream on each side. No scene setup in the loop.
use std::{hint::black_box, time::Instant};
mod shot;
#[inline(never)]
fn place(ids: &[u32], id: u32) -> i64 {
    ids.iter().position(|n| *n == id).map_or(-1, |at| at as i64)
}
fn sample(k: bool, ids: &[u32], keys: &[u32]) -> (u128, i64) {
    let start = Instant::now();
    let mut sum = 0;
    for _ in 0..500 {
        for &key in black_box(keys) {
            sum += if k {
                shot::ffi::apple_snapshot_place(black_box(ids), key).unwrap()
            } else {
                place(black_box(ids), key)
            };
        }
    }
    (start.elapsed().as_nanos(), black_box(sum))
}
fn main() {
    let ids: [u32; 256] = std::array::from_fn(|i| (i as u32).wrapping_mul(2654435761));
    let keys: [u32; 257] = std::array::from_fn(|i| ids.get(i).copied().unwrap_or(u32::MAX));
    for key in keys {
        assert_eq!(place(&ids, key), shot::ffi::apple_snapshot_place(&ids, key).unwrap());
    }
    println!("round,rust_ns,k_ns,rust_control_ns,sum,shared_input_bytes");
    for round in 0..10 {
        let first = sample(round % 2 == 1, &ids, &keys);
        let second = sample(round % 2 == 0, &ids, &keys);
        let (rust, k) = if round % 2 == 0 { (first, second) } else { (second, first) };
        let control = sample(false, &ids, &keys);
        assert_eq!(rust.1, k.1);
        assert_eq!(rust.1, control.1);
        println!("{round},{},{},{},{},{}", rust.0, k.0, control.0, rust.1,
                 size_of_val(&ids) + size_of_val(&keys));
    }
}
