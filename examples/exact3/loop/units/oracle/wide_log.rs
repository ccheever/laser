fn lo_wide_log(units: &Units, errors: &[String], wide_ms: u64, steps: u64) {
    use std::io::Write;
    let Some(path) = std::env::var_os("LOOP_WIDE_OBSERVATIONS") else {
        return;
    };
    let (keys, text) = lo_rows(units);
    let ids: Vec<_> = units.units.iter().map(|u| &u.id).collect();
    let line =
        serde_json::to_string(&(keys, text, lo_flags(units), ids, errors, wide_ms, steps)).unwrap();
    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .unwrap();
    writeln!(f, "{line}").unwrap();
}

#[test]
fn lo_wide_cases() {
    let mut seed = 0x9aa1742401;
    for n in 0..=32 {
        for _ in 0..3 {
            let units = lo_wide_sample(&mut seed, n);
            let before = units.work.counts().steps;
            let (wide, errors) = units.lo_wide_reference();
            lo_wide_log(&units, &errors, wide, units.work.counts().steps - before);
        }
    }
}
