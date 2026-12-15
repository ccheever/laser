fn lo_resource_log(units: &[Unit], limit: usize, result: &Result<(), String>) {
    use std::io::Write;
    let Some(path) = std::env::var_os("LOOP_PRODUCT_OBSERVATIONS") else {
        return;
    };
    let packet = LoResources::pack(units);
    let line = serde_json::to_string(&(packet, limit, result.as_ref().err())).unwrap();
    let mut stream = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .unwrap();
    writeln!(stream, "{line}").unwrap();
}

#[test]
fn lo_resource_cases() {
    for kind in 0..=64 {
        let units = lo_resource_units(kind);
        for limit in [0, 1, 3, usize::MAX] {
            let _ = validate_product_resources(&units, limit);
        }
    }
}
