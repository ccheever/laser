// Isolate the unchanged, context-free Rust method before linking the full suite.
include!(env!("RUST_METHOD"));

fn main() {
    let src = include_str!(env!("CENSUS_TESTS"));
    for row in src.lines().filter(|line| line.contains(".handlers.len = ")) {
        let count = row.split_once(" = ").unwrap().1.trim_end_matches(';').parse().unwrap();
        record(count);
    }
    for count in [0, 1, 2, u32::MAX] {
        record(count);
    }
    let mut seed = 0x43af2291u32;
    for _ in 0..12 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        record(seed);
    }
}
fn record(count: u32) {
    println!("one\t{count}\t{}", one_handler(count).err().unwrap_or_default());
}
