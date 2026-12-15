fn lo_route_log(
    gate: bool,
    source: bool,
    exempt: bool,
    prepare: bool,
    paths: &[String],
    package: Option<&str>,
    replies: &[(u32, bool)],
    answer: bool,
) {
    use std::io::Write;
    let Some(path) = std::env::var_os("LOOP_ROUTE_OBSERVATIONS") else {
        return;
    };
    let entry = (
        gate, source, exempt, prepare, paths, package, replies, answer,
    );
    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .unwrap();
    writeln!(f, "{}", serde_json::to_string(&entry).unwrap()).unwrap();
}

#[test]
fn lo_route_cases() {
    for row in lo_route_inputs() {
        let mut calls = Vec::new();
        let reply = lo_route_stock(&row, |code| {
            let yes = code != row.failure;
            calls.push((code, yes));
            yes
        });
        lo_route_log(
            row.gate,
            row.source,
            row.exempt,
            row.prepare,
            &row.paths,
            row.package.as_deref(),
            &calls,
            reply,
        );
    }
}
