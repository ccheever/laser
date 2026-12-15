fn lo_projection_log(units: &Units, keys: &[LoKey<'_>]) {
    use std::io::Write;
    let Some(file) = std::env::var_os("LOOP_PROJECTION_OBSERVATIONS") else {
        return;
    };
    let (values, text) = lo_index_pack(units, keys);
    let line = serde_json::to_string(&(values, text, lo_projection_reference(keys))).unwrap();
    let mut out = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(file)
        .unwrap();
    writeln!(out, "{line}").unwrap();
}

#[test]
fn lo_projection_cases() {
    let mut seed = 0x4c0ae9;
    let units = lo_empty();
    for n in 0..256 {
        lo_projection_log(&units, &lo_projection_sample(&mut seed, n % 32));
    }
}
