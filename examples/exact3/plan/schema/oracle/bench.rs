#[path = "digest.rs"]
mod digest;
include!(env!("SCHEMA_BINDINGS"));
extern crate self as schema_rows;
pub use ffi as schema;
#[path = "bridge.rs"]
mod bridge;
use std::{hint::black_box, time::Instant};

fn once(bytes: &[u8], k: usize) {
    let input = black_box(bytes);
    let hash = if k == 1 {
        let n = input.len();
        let mut result = [0];
        assert_eq!(
            ffi::plan_schema_digest(
                input,
                1,
                0,
                &mut vec![0; n],
                &mut vec![0; n],
                &mut vec![0; n + 64],
                &mut result
            )
            .unwrap(),
            0
        );
        result[0]
    } else if k == 3 {
        bridge::core_abi_digest(serde_json::from_slice(input).unwrap())
    } else {
        digest::core_abi_digest(serde_json::from_slice(input).unwrap())
    };
    assert_eq!(black_box(hash), exact_plan::FORMAT_DIGEST);
}

#[cfg(accounting)]
mod heap;

#[cfg(accounting)]
fn main() {
    let bytes = include_bytes!("format.json");
    heap::measure("rust", || once(bytes, 0));
    heap::measure("k", || once(bytes, 1));
    heap::measure("value", || once(bytes, 3));
}

#[cfg(not(accounting))]
fn main() {
    let bytes = include_bytes!("format.json");
    let mut samples = [0u128; 4];
    for r in 0..12 {
        for j in 0..4 {
            let k = (r + j) % 4;
            let start = Instant::now();
            for _ in 0..12 {
                once(bytes, k);
            }
            samples[k] = start.elapsed().as_nanos() / 12;
        }
        if r != 0 {
            println!(
                "{},{},{},{}",
                samples[0], samples[1], samples[2], samples[3]
            );
        }
    }
}
