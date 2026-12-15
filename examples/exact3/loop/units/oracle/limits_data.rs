fn lo_limits_data(settings: &Settings) -> (u32, u64, u64, u64) {
    let present = settings.simulator_limit.is_some() as u32
        + 2 * settings.browser_limit.is_some() as u32
        + 4 * settings.selection_margin_ms.is_some() as u32;
    (
        present,
        settings.simulator_limit.unwrap_or_default() as u64,
        settings.browser_limit.unwrap_or_default() as u64,
        settings.selection_margin_ms.unwrap_or_default(),
    )
}
