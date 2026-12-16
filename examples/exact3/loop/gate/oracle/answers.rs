// First calls in the adapter contract that have standalone Rust bodies.
#[test]
fn lo_gate_answers() {
    let mut unit=Unit::default();
    unit.check="true".into();
    unit.budget_ms=Some(4);
    let miss=BudgetMiss { unit:"row".into(),observed_ms:4,measured_ms:1,
        budget_ms:1,deps_files:0,confirmation:None };
    let mut report=GateReport::default();
    report.verdict.failures.push(finding(&unit,"interrupted: stop".into()));
    let values=serde_json::json!({
        "build":build_command("cargo test --doc").unwrap().len(),
        "prepare":prepare_part_only_builds("env A=1 cargo build"),
        "text":text(&unit).len(),
        "stale":miss.stale_declaration(),
        "relative":relative_diagnostic("/tmp/name",&lo_paths()).len(),
        "discovery":discovery_allowance(Duration::ZERO).as_nanos() as u64,
        "interrupted":report.interruption().is_some()
    });
    fs::write(std::env::var("LO_GATE_ANSWERS").unwrap(),values.to_string()).unwrap();
}
