#![allow(dead_code, unused_macros)]
include!("fixtures.rs");

fn main() {
    let sim = forest(1000).unwrap();
    let all = entities(&sim);
    let read = sim.world();
    let mut checksum = 0u64;
    let start = std::time::Instant::now();
    for _ in 0..2000 {
        for &root in all.iter().step_by(10) {
            let mut cursor = read.children(std::hint::black_box(root));
            for e in [
                cursor.next(),
                cursor.next_back(),
                cursor.next(),
                cursor.next_back(),
            ] {
                checksum = checksum
                    .wrapping_mul(31)
                    .wrapping_add(e.map_or(0, |x| x.index as u64));
            }
        }
    }
    println!("{} {checksum}", start.elapsed().as_nanos());
}
