// One equivalent public call per input. Both arms return the resulting flag.
use exact_apple_session::{accessibility::exact_links_accessibility_walk, links::Registry};
use std::{hint::black_box, time::Instant};

#[link(name = "apple", kind = "static")]
extern "C" {
    fn laser_apple_accessibility(flags: u32, value: *mut u32) -> u32;
}

#[inline(never)]
fn select(input: u32, use_k: bool) -> u32 {
    let mut r = Registry::core();
    r.accessible = input & 2 != 0;
    if use_k {
        let mut result = 0;
        assert_eq!(unsafe { laser_apple_accessibility(input, &mut result) }, 0);
        r.accessible = result & 2 != 0;
    } else {
        unsafe { exact_links_accessibility_walk((&mut r as *mut Registry).cast()) };
    }
    black_box(&r);
    r.accessible as u32
}

fn sample(use_k: bool) -> u128 {
    let mut checksum = 0;
    let start = Instant::now();
    for n in 0..1_000_000 {
        checksum += select(black_box(1 | (n & 2)), use_k);
    }
    let elapsed = start.elapsed().as_nanos();
    assert_eq!(checksum, 1_000_000);
    elapsed
}

fn main() {
    println!("accessibility_walk 1000000 calls, nanoseconds, registry_bytes={}", std::mem::size_of::<Registry>());
    sample(true);
    sample(false);
    for i in 0..9 {
        let first = i % 2 == 0;
        let a = sample(first);
        let b = sample(!first);
        let (k, rust) = if first { (a,b) } else { (b,a) };
        println!("pair={i} k={k} rust={rust}");
    }
}
