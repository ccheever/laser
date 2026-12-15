fn lo_selection_log(
    units: &[Unit],
    changed: &BTreeSet<String>,
    controls: Option<&BTreeMap<String, Vec<bool>>>,
    all: bool,
    trace: &[LoSelectionCall],
    text: &str,
    result: &Selection,
) {
    use std::io::Write;
    let Some(file) = std::env::var_os("LOOP_SELECTION_OBSERVATIONS") else {
        return;
    };
    let (rows, keys, hits, _) = lo_selection_inputs(units, changed, controls);
    let line = serde_json::to_string(&(
        all,
        rows,
        keys,
        hits,
        text,
        trace,
        &result.gate,
        &result.hourly,
        &result.widened,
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
fn lo_selection_cases() {
    let mut seed = 0xbaa1a7f3;
    for index in 0..518 {
        let case = lo_selection_sample(&mut seed, index);
        let (result, trace, text) = lo_selection_reference(&case);
        lo_selection_log(
            &case.units,
            &case.paths,
            Some(&case.hits),
            case.all,
            &trace,
            &text,
            &result,
        );
    }
}
