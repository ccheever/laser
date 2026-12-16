// Compile with each combination of overflow-checks and debug-assertions.
// Exercise the same += 1 operation as the Rust counter, then the adapter.
#[allow(dead_code)]
mod k {
    include!(env!("K_ABI"));
}
include!(env!("COLLATOR"));
use std::panic::{catch_unwind, AssertUnwindSafe};
fn main() {
    let checked = std::env::args().nth(1).unwrap() == "yes";
    let mut counter = std::hint::black_box(u64::MAX);
    let reference = catch_unwind(AssertUnwindSafe(|| counter += 1));
    assert_eq!(reference.is_err(), checked);
    let blob = std::fs::read("all.blob").unwrap();
    let mut c = CollatorCatalogue::from_postcard(&blob).unwrap();
    let opt = CollatorOptions::default();
    c.state[..2].fill(u32::MAX);
    let result = catch_unwind(AssertUnwindSafe(|| c.compare("en", &opt, "a", "b")));
    assert_eq!(result.is_err(), checked);
    if let Ok(order) = result {
        assert_eq!(order, Ok(Ordering::Less));
    }
    assert_eq!(c.cache_len(), 1);
    assert_eq!(c.formatter_builds(), counter);
    // Insertion preceded the checked panic. The retry must hit the same slot.
    assert_eq!(c.compare("en", &opt, "a", "b"), Ok(Ordering::Less));
    assert_eq!(c.formatter_builds(), counter);
    assert_eq!(c.cache_len(), 1);
    println!("rollover ok");
}
