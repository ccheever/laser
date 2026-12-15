fn lo_review_log(unit: &Unit, command: &Result<(), String>, messages: &[String]) {
    use std::io::Write;
    let Some(path) = std::env::var_os("LOOP_REVIEW_OBSERVATIONS") else {
        return;
    };
    let ms = unit.measured_ms.map(|n| n.to_string());
    let record = (
        &unit.id,
        &unit.prepare,
        ms,
        command.as_ref().err(),
        messages,
    );
    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .unwrap();
    writeln!(f, "{}", serde_json::to_string(&record).unwrap()).unwrap();
}

#[test]
fn lo_review_cases() {
    for (u, result) in lo_review_inputs() {
        lo_review_log(&u, &result, &lo_review_stock::run(&u, result.clone()));
    }
}
