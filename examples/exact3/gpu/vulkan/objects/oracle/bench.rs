use std::{hash::Hasher, hint::black_box, time::Instant};

mod k {
    include!("abi/unit.rs");
}

#[inline(never)]
fn rust(q: &mut [u64]) -> u32 {
    let mut h = FxHasher(q[0]);
    for &word in &q[1..] {
        h.write_u64(word);
    }
    q[0] = h.finish();
    0
}

fn main() {
    let mut q = [0u64; 33];
    for (i, v) in q.iter_mut().enumerate() {
        *v = (i as u64).wrapping_mul(0x9e3779b97f4a7c15);
    }
    let f: fn(&mut [u64]) -> u32 = if std::env::args().nth(1).unwrap() == "K" {
        |q| k::gv_objects_hash(q).unwrap()
    } else {
        rust
    };
    let start = Instant::now();
    for _ in 0..500_000 {
        assert_eq!(f(black_box(&mut q)), 0);
    }
    println!("500000 {} {}", q[0], start.elapsed().as_nanos());
}
