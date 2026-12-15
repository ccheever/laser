fn lo_limits_sample(i: usize) -> Settings {
    let slots = [None, Some(0), Some(1), Some(3), Some(usize::MAX)];
    let prices = [
        None,
        Some(0),
        Some(1),
        Some(30000),
        Some(30001),
        Some(u64::MAX),
    ];
    Settings {
        simulator_limit: slots[i % 5],
        browser_limit: slots[(i / 5) % 5],
        selection_margin_ms: prices[(i / 25) % 6],
        ..Default::default()
    }
}
