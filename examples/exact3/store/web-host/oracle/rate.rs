#[path = "store/web-host/src/debt.rs"]
mod debt;
#[path = "store/web-host/src/pool.rs"]
mod pool;

fn main() {
    // pool/even.rs pinned, the discontinuity on each side of PER, plus a fixed seed.
    let mut sizes = vec![
        0,
        33 << 20,
        430_000_000,
        debt::PER - 1,
        debt::PER,
        debt::PER + 1,
        u64::MAX,
    ];
    let mut seed = 31_u64;
    for _ in 0..32 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        sizes.push(seed);
    }
    for size in sizes {
        println!("{size} {}", debt::rate(size));
    }
}
