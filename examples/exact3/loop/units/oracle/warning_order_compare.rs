pub(super) fn lo_warning_compare() -> usize {
    let mut seed = 0x9aa3b905;
    for n in 0..1_000_000 {
        let cases = lo_warning_sample(&mut seed, n % 19);
        let port = lo_warning_order(cases.clone());
        assert_eq!(port, lo_stock_messages(cases));
    }
    1_000_000
}
