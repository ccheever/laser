fn lo_definition_log(id: &str, d: &LoDefinition, result: &Result<Unit, String>) {
    use std::io::Write;
    let Some(file) = std::env::var_os("LOOP_DEFINITION_OBSERVATIONS") else {
        return;
    };
    let line = serde_json::to_string(&(
        id,
        d.info,
        &d.readings,
        &d.words,
        d.counts,
        &d.text,
        result.as_ref().map(|u| &u.paths).ok(),
        result.as_ref().err(),
    ))
    .unwrap();
    let mut out = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(file)
        .unwrap();
    writeln!(out, "{line}").unwrap();
}

#[test]
fn lo_definition_cases() {
    let mut seed = 0x70a23bb8;
    for i in 0..1800 {
        let (unit, f) = lo_definition_sample(&mut seed, i);
        let id = unit.id.clone();
        let data = lo_definition_data(&unit, f[0], f[1], f[2], f[3], f[4]);
        let result = lo_definition_reference(unit, f);
        lo_definition_log(&id, &data, &result);
    }
}
