fn lo_settings_log(d: &LoSettings, result: &Result<Vec<u32>, String>) {
    use std::io::Write;
    let Some(file) = std::env::var_os("LOOP_SETTINGS_OBSERVATIONS") else {
        return;
    };
    let line = serde_json::to_string(&(
        &d.ids,
        &d.checks,
        &d.rows,
        &d.tools,
        &d.builds,
        &d.resources,
        &d.names,
        &d.text,
        result.as_ref().ok(),
        result.as_ref().err(),
    ))
    .unwrap();
    let mut output = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(file)
        .unwrap();
    writeln!(output, "{line}").unwrap();
}

#[test]
fn lo_settings_cases() {
    let mut seed = 0x70a23bb8;
    for i in 0..500 {
        let (mut units, settings) = lo_settings_sample(&mut seed, i);
        let data = lo_settings_data(&units, &settings);
        let result = lo_settings_reference(&mut units, &settings);
        lo_settings_log(&data, &result);
    }
}
