// Interpose only on the disposable observer. All bodies are those at the pin.
fn run(
    o: &SubmitOptions,
    mode: Mode,
    gate: impl FnMut(&GateOptions, &str, bool, Option<&str>, bool) -> GateReport,
) -> QueueVerdict {
    let v = stock_run(o, mode, gate);
    let (op, tip) = match mode {
        Mode::Submit => (1, false),
        Mode::Check {
            use_tip_message,
            admission,
        } => (2 + admission as u32, use_tip_message),
    };
    let row = serde_json::json!([
        op,
        tip,
        o.branch,
        o.message,
        o.owner,
        o.owner_override,
        o.deny.is_some(),
        v.passed,
        v.landed.is_some(),
        v.gate.is_some(),
        v.cleanup.is_some(),
        v.failures
            .iter()
            .map(|f| (&f.command, refusal_kind(&f.reason)))
            .collect::<Vec<_>>(),
        v.gate_not_run,
        v.checks_not_run,
        v.authorized_rows,
        v.budget_misses.len()
    ]);
    observe("runs", row);
    v
}

fn verify_gate(
    v: &mut QueueVerdict,
    report: GateReport,
    phase: Instant,
    view: &Path,
    tree: &str,
) -> Result<(), String> {
    let result = stock_verify_gate(v, report, phase, view, tree);
    let gate = v.gate.as_ref().unwrap();
    let g = &gate.verdict;
    let code = match result.as_ref().err().map(String::as_str) {
        None => 0,
        Some(s) if s.starts_with("interrupted:") => 1,
        Some(s) if s.contains("returned no revision checks") => 70,
        Some(s) if s.contains("privacy categories were unchecked") => 71,
        Some(s) if s.contains("gate units were not run") => 72,
        Some(s) if s.contains("integrated gate failed") => 73,
        Some(s) if s.contains("verified worktree") => 74,
        Some(s) if s.contains("verified index") => 75,
        _ => panic!("unrecognized gate answer {result:?}"),
    };
    observe(
        "gates",
        serde_json::json!([
            g.passed,
            g.checks.is_some(),
            g.checks.as_ref().is_some_and(|c| !c.unchecked.is_empty()),
            g.not_run.is_some(),
            !g.failures.is_empty(),
            gate.interruption().is_some(),
            g.tree.as_deref().unwrap_or_default() == tree,
            gate.index == tree,
            code
        ]),
    );
    result
}

fn observe(key: &str, row: serde_json::Value) {
    use std::io::Write;
    let file = Path::new(env!("QUEUE_OBSERVE")).join(key);
    let mut f = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(file)
        .unwrap();
    f.write_all(format!("{row}\n").as_bytes()).unwrap();
}
