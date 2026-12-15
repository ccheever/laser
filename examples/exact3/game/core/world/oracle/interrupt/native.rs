#[path = "abi/driver.rs"]
mod k;
use std::fs;

fn main() {
    for n in [12, 1600] {
        let mut rows = vec![0u32; n * 9 + 240];
        let mut held = vec![0u32; rows.len()];
        for (prefix, code) in [("changes", 0), ("skipped", 7)] {
            let input = fs::read(format!("{prefix}-{n}.bin")).unwrap();
            assert_eq!(k::gc_twin_interrupt(&input, &mut rows, &mut held).unwrap(), code, "layout {n} {prefix}");
        }
    }
    println!("Native matched watches, skipped events and poison in two layouts");
}
