use sha2::{Digest, Sha256};
use std::hint::black_box;
use std::time::Instant;
include!("abi/receipts.rs");
include!("reference.rs");

fn k(value: &str) -> String {
    let mut bytes = vec![0; 64];
    let mut work = vec![0; 8 + value.len()];
    let n = ffi::lo_receipts_component(value.as_bytes(), &mut work, &mut bytes).unwrap();
    assert_eq!(n as usize, work.len());
    String::from_utf8(bytes).unwrap()
}

fn main() {
    let inputs = ["test -s leaf/src/lib.rs", "test -s app/src/lib.rs", "true"];
    for s in inputs {
        assert_eq!(component(s), k(s));
    }
    let f: fn(&str) -> String = match std::env::args().nth(1).unwrap().as_str() {
        "k" => k,
        "rust" => component,
        _ => unreachable!(),
    };
    let start = Instant::now();
    for _ in 0..20_000 {
        for s in inputs {
            black_box(f(black_box(s)));
        }
    }
    let elapsed = start.elapsed().as_nanos();
    println!("{elapsed}");
}
