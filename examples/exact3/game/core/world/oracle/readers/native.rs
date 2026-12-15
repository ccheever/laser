#[path = "abi/driver.rs"]
mod k;
use std::fs;

fn main() {
    for (n, skip) in [(1, 0), (12, 0), (513, 0), (1600, 0), (1, 1), (12, 1)] {
        let mut rows = vec![0u32; n * 9 + 240];
        let input = fs::read(format!("{n}-{skip}.bin")).unwrap();
        assert_eq!(k::gc_twin_readers(&input, &mut rows).unwrap(), 100 * skip, "layout {n} skip {skip}");
    }
    println!("Native matched 160 frames and refused both unmarked runs");
}
