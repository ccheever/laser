// Timing baseline for the budget report, named before measuring.
// Workload: 64 catalogs from lo_report_sample over fixed seeds, each priced
// with rows on a fresh Units (Rust caches closures per Units), 16 rounds per
// arm. Arms: the stock report, the K report through the adapter (catalog
// conversion, loans, K and decoding), the conversion alone, and a second
// stock run as the noise control. Twelve pairs alternate the order; pair 0
// is warm-up and is not printed. Units are built outside the clock.
pub(super) fn lo_report_bench() {
    use std::{hint::black_box, time::Instant};
    let seeds: Vec<u64> =
        (0..64u64).map(|i| 0x5eed_2026_1216_0000 ^ i.wrapping_mul(0x9e37_79b9_7f4a_7c15)).collect();
    type Arm<'a> = &'a dyn Fn(&Units, &mut Vec<PricedPath>) -> u64;
    let time = |arm: Arm| {
        let (mut ns, mut calls, mut bytes, mut checksum) = (0u128, 0u64, 0u64, 0u64);
        for _ in 0..16 {
            let units: Vec<Units> = seeds.iter().map(|&s| lo_report_sample(s)).collect();
            let (c0, b0) = (LO_ALLOCS.load(Relaxed), LO_BYTES.load(Relaxed));
            let clock = Instant::now();
            for u in black_box(&units) {
                let mut rows = Vec::new();
                checksum = checksum.wrapping_mul(31).wrapping_add(black_box(arm(u, &mut rows)));
            }
            ns += clock.elapsed().as_nanos();
            calls += LO_ALLOCS.load(Relaxed) - c0;
            bytes += LO_BYTES.load(Relaxed) - b0;
        }
        (ns, calls, bytes, checksum)
    };
    let digest = |(d, e): (BudgetDistribution, Vec<String>), rows: &Vec<PricedPath>| {
        let mut h = d.median_ms.to_bits() ^ d.wide_ms ^ (d.count as u64) << 40;
        for (name, ms) in &d.largest {
            h = h.wrapping_mul(1099511628211) ^ (name.len() as u64) ^ ms;
        }
        for error in &e {
            h = h.wrapping_mul(1099511628211) ^ error.len() as u64;
        }
        for (path, sum, selected) in rows {
            h = h.wrapping_mul(1099511628211) ^ (path.len() as u64) ^ sum ^ selected.len() as u64;
        }
        h
    };
    let rust = |u: &Units, rows: &mut Vec<PricedPath>| {
        let report = u.budget_report_for(Some(&mut *rows));
        digest(report, rows)
    };
    let port = |u: &Units, rows: &mut Vec<PricedPath>| {
        let report = lo_report_port(u, Some(&mut *rows));
        digest(report, rows)
    };
    let convert = |u: &Units, _: &mut Vec<PricedPath>| {
        let (words, text, inputs) = lo_report_catalog(u);
        (words.len() + text.len() + inputs.len()) as u64
    };
    let expect = time(&rust).3;
    assert_eq!(expect, time(&port).3);
    println!("pair,rust_ns,repeat_ns,k_ns,convert_ns,rust_calls,rust_bytes,k_calls,k_bytes,convert_calls,convert_bytes,checksum");
    for i in 0..12 {
        let (r, k, c, t) = if i % 2 == 0 {
            (time(&rust), time(&port), time(&convert), time(&rust))
        } else {
            let (t, c, k, r) = (time(&rust), time(&convert), time(&port), time(&rust));
            (r, k, c, t)
        };
        assert_eq!((r.3, k.3, t.3), (expect, expect, expect));
        if i > 0 {
            println!(
                "{i},{},{},{},{},{},{},{},{},{},{},{expect}",
                r.0, t.0, k.0, c.0, r.1, r.2, k.1, k.2, c.1, c.2
            );
        }
    }
}
