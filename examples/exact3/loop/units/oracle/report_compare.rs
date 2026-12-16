// The stock report against K on the same catalogs, with and without rows.
// Medians compare as bits; every string, price and index compares exactly.
pub(super) fn lo_report_compare() -> usize {
    let mut seed = 0x5eed_2026_1215_0001u64;
    let mut compared = 0;
    for i in 0..1_000_000u64 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(i);
        let stock = lo_report_sample(seed);
        let port = lo_report_sample(seed);
        let want = i % 2 == 0;
        let (mut a, mut b) = (Vec::new(), Vec::new());
        let expected = stock.budget_report_for(want.then_some(&mut a));
        let actual = lo_report_port(&port, want.then_some(&mut b));
        let key = |(d, e): &(BudgetDistribution, Vec<String>)| {
            (d.largest.clone(), d.median_ms.to_bits(), d.count, d.wide_ms, e.clone())
        };
        assert_eq!(key(&expected), key(&actual), "report sample {i} seed {seed:#x}");
        assert_eq!(a, b, "rows of sample {i} seed {seed:#x}");
        compared += 1;
    }
    compared
}
