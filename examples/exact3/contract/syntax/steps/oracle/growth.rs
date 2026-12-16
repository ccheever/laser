// Replay the audit's top-level scaling case. No logging or header
// generation is in the timer. Compare full answers outside the timer.
use std::fmt::Write;
use std::hint::black_box;
use std::time::Instant;

fn main() {
    println!("tests padding_bytes rust_ns k_ns");
    for (count, padding) in [(2500, 0), (5000, 0), (10000, 0), (20000, 0), (2500, 200000)] {
        let mut src = String::new();
        for i in 0..count {
            let target = if i == 0 && padding != 0 { "a".repeat(padding) } else { "a".to_owned() };
            writeln!(src, "test \"t{i}\"\n  tap \"{target}\"").unwrap();
        }
        let start = Instant::now();
        let stock = contract_syntax::parse_source_partial_raw(black_box(&src), 1).unwrap();
        let rust_ns = start.elapsed().as_nanos();
        let start = Instant::now();
        let actual = adapted::parse_source_partial_raw(black_box(&src), 1).unwrap();
        let k_ns = start.elapsed().as_nanos();
        assert_eq!(stock.tests.len(), count);
        assert!(format!("{stock:?}") == format!("{actual:?}"), "different result at {count}");
        println!("{count} {padding} {rust_ns} {k_ns}");
    }
}
