fn lo_limits_log(
    settings: &Settings,
    result: &Result<(u64, crate::hourly::schedule::Pools), String>,
) {
    use std::io::Write;
    let Some(file) = std::env::var_os("LOOP_LIMITS_OBSERVATIONS") else {
        return;
    };
    let values = result.as_ref().map(|(p, v)| {
        [
            v.simulator as u64,
            v.browser as u64,
            *p,
            v.early_target as u64,
        ]
    });
    let line =
        serde_json::to_string(&(lo_limits_data(settings), values.ok(), result.as_ref().err()))
            .unwrap();
    let mut out = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(file)
        .unwrap();
    writeln!(out, "{line}").unwrap();
}

#[test]
fn lo_limits_cases() {
    for i in 0..150 {
        let settings = lo_limits_sample(i);
        lo_limits_log(&settings, &lo_limits_stock(&settings));
    }
}
