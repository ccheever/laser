pub(super) fn lo_wide_compare() -> usize {
    let mut seed = 0x2341603;
    let mut count = 0;
    for i in 0..1_000_000 {
        let units = lo_wide_sample(&mut seed, i % 13);
        assert_eq!(lo_wide(&units), units.lo_wide_reference());
        count += 1;
    }
    count
}
