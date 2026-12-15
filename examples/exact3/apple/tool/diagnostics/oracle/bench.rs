#[allow(dead_code)]
#[path = "../src/failure.rs"]
mod failure;
use exact_diag::{ids, Class};
use failure::Failure;
use std::hint::black_box;
use std::time::Instant;
include!(env!("DIAG_BINDINGS"));

fn main() {
    let items = [
        Failure::usage(ids::CLI_UNKNOWN_FLAG, "unknown option"),
        Failure::environment("runtime"),
        Failure::Findings(vec![]),
        Failure::Admission(vec![]),
        Failure::from("defect"),
        Failure::Compile(Box::new(
            contract::compile("not a component").err().unwrap(),
        )),
    ];
    let mut indices = [0usize; 4096];
    let mut seed = 383u32;
    for slot in &mut indices {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        *slot = seed as usize % items.len();
    }
    let sample = |arm| {
        let then = Instant::now();
        let mut sum = 0u64;
        for _ in 0..256 {
            for &i in black_box(&indices) {
                let result = if arm == 1 {
                    ffi::at_failure_class(black_box(i as u32)).unwrap()
                } else {
                    match black_box(&items[i]).class() {
                        Class::Finding => 1,
                        Class::Usage => 2,
                        Class::Environment => 3,
                        Class::Internal => 4,
                    }
                };
                sum += black_box(result) as u64;
            }
        }
        (then.elapsed().as_nanos(), sum)
    };
    println!("pair,rust_ns,k_ns,control_rust_ns,checksum");
    for i in 0..8 {
        let a = sample(i % 2);
        let b = sample(1 - i % 2);
        let control = sample(0);
        assert_eq!(a.1, b.1);
        assert_eq!(a.1, control.1);
        let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
        println!("{i},{},{},{},{}", r.0, k.0, control.0, r.1);
    }
}
