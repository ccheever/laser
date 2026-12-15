pub fn lo_limits_compare() -> usize {
    let mut seed = 0x9fe5eb288u64;
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut settings = lo_limits_sample(i);
        if i % 2 == 0 {
            settings.simulator_limit = Some((seed >> 17) as usize);
        }
        if i % 3 == 0 {
            settings.browser_limit = Some((seed >> 7) as usize);
        }
        if i % 7 == 0 {
            settings.selection_margin_ms = Some(seed % 40000);
        }
        assert_eq!(lo_limits_port(&settings), lo_limits_stock(&settings));
    }
    1_000_000
}
