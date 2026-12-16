#![allow(dead_code, unused_macros)]
include!("fixtures.rs");

// The integrated save path through Links' Data: a Forest(1000) (1,000
// Links rows, 900 parented poses) saved and loaded 200 times. Stock Rust
// runs the derive; Rust over K runs tree/codec.lsrk for every row, the
// relation decode and the load's check.
fn main() {
    let sim = forest(1000).unwrap();
    let mut checksum = 0u64;
    let start = std::time::Instant::now();
    for _ in 0..200 {
        let bytes = std::hint::black_box(&sim).save_uncompressed();
        let loaded = Sim::load::<Forest>(&bytes).unwrap();
        checksum = checksum.wrapping_mul(31).wrapping_add(bytes.len() as u64);
        checksum ^= loaded.world().children(entities(&loaded)[0]).count() as u64;
    }
    let elapsed = start.elapsed().as_nanos();
    // Outside the timing: the last load equals the original.
    let again = Sim::load::<Forest>(&sim.save_uncompressed()).unwrap();
    checksum = checksum.wrapping_mul(31).wrapping_add(again.hash());
    println!("{elapsed} {checksum}");
}
