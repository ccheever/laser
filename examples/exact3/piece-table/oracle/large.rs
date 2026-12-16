// Deterministically permute all paths. Compare errors as well as every
// entry in the map, without imposing a clock threshold on a shared host.
fn large_index() {
    use std::fmt::Write;
    use std::time::Instant;
    let compare = |text: &str, kind: &str, n: usize| {
        let start = Instant::now();
        let want = reference::ceilings(text).unwrap();
        let rust = start.elapsed();
        let start = Instant::now();
        let got = adapter::ceilings(text).unwrap();
        let laser = start.elapsed();
        assert_eq!(got, want);
        println!("large {n} {kind} matched");
        eprintln!("large {n} {kind} timings, Rust {rust:?}, K adapter {laser:?}");
    };
    for n in [20_000usize, 100_000] {
        let mut rows = String::new();
        for i in 0..n {
            let key = (i * 7919) % n;
            writeln!(rows, "[[piece]]\npath='file-{key}'\nceiling={i}").unwrap();
        }
        compare(&rows, "rows", n);
    }
    let mut row = String::from("[[piece]]\npath='big'\nceiling=1\ngrow=[");
    for i in 0..20_000 {
        write!(row, "[1,'reason-{}'],", (i * 7919) % 20_000).unwrap();
    }
    row.push(']');
    compare(&row, "growths", 20_000);
    row.pop();
    row.push_str("[1,'reason-0']]");
    let want = reference::validate(&row).unwrap_err();
    assert_eq!(adapter::validate(&row).unwrap_err(), want);
}
