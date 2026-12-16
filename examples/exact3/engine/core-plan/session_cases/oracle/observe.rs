// Use --nocapture. No collection growth or formatting buffer on the measured
// thread. Each libtest case runs on a named thread, including integration tests.
fn session_cases(op: &str, row: &[u64]) {
    let task = std::thread::current();
    if let Some(name) = task.name() {
        std::eprintln!("\nCP_CASE\t{name}\t{op}\t{row:?}");
    }
}

fn session_cases_write(
    plan: &Plan,
    ty: exact_plan::TypesId,
    value: &Value,
    result: &Result<(), exact_core_eval::ValueError>,
) {
    use exact_core_eval::ValueError;
    use exact_plan::TypeKind;
    let task = std::thread::current();
    let Some(name) = task.name() else { return };
    if !(name.contains("root_settings_arrive")
        || name.starts_with("a_trap_after")
        || name.starts_with("press_uses")
        || name.starts_with("a_bound_argument")
        || name.starts_with("refused_delivery"))
    {
        return;
    }
    let kind = match plan.type_(ty).kind {
        TypeKind::Number => 0,
        TypeKind::Bool => 1,
        TypeKind::String => 2,
        _ => return,
    };
    let status = match result {
        Ok(()) => 0,
        Err(ValueError::Type) => 1,
        Err(ValueError::NonFinite) => 2,
        Err(ValueError::StringTooLong) => 3,
    };
    let mut row = vec![kind, status];
    row.extend(value.to_bytes().into_iter().map(u64::from));
    session_cases("write", &row);
}

fn session_cases_parent(plan: &Plan, id: exact_plan::NodesId, selection: u32, answer: bool) {
    if std::thread::current().name() != Some("state::landed_tests::an_unselected_window_never_reads_the_parent_bindings") {
        return;
    }
    let mut row = vec![selection.into(), id.0.into(), answer as u64];
    if selection != 0 {
        let node = plan.node(id);
        row.extend([node.node_type as u64, node.bindings.len as u64]);
        let mut pool = Vec::new();
        for key in node.bindings.iter() {
            let binding = plan.binding(key);
            row.push(((binding.kind as u64) << 16) | u64::from(binding.id));
            let offset = u32::try_from(pool.len()).expect("binding pool exceeds u32");
            row.push((u64::from(offset) << 32) | u64::from(binding.expr.len));
            pool.extend_from_slice(plan.code(binding.expr));
        }
        row.extend(pool.into_iter().map(u64::from));
    }
    session_cases("parent", &row);
}
