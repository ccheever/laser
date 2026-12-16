pub(crate) fn placed(plan: &exact_plan::Plan) -> BTreeSet<String> {
    let mut tags = Vec::new();
    let mut calls = 0usize;
    for node in plan.nodes.iter() {
        for id in node.bindings.iter() {
            let binding = plan.binding(id);
            let code = plan.read_code(plan.code(binding.expr));
            let result =
                cli_k::placed::cli_placed(binding.kind as u32, binding.id.into(), code.0).unwrap();
            calls += 1;
            if result >= 0 {
                tags.push(plan.str(exact_plan::StrId(result as u32)));
            }
        }
    }
    crate::pkg_trace::record("placed", calls);
    let names = crate::pkg_types::ordered(tags.into_iter());
    assert!(names.windows(2).all(|pair| pair[0] < pair[1]));
    names.into_iter().collect()
}
