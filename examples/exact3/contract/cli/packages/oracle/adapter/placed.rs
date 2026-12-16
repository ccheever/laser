pub(crate) fn placed(plan: &exact_plan::Plan) -> BTreeSet<String> {
    let mut tags = BTreeSet::new();
    let mut calls = 0usize;
    for node in plan.nodes.iter() {
        for id in node.bindings.iter() {
            let binding = plan.binding(id);
            let code = plan.read_code(plan.code(binding.expr));
            let result = cli_k::placed::cli_placed(binding.kind as u32, binding.id.into(), code.0)
                .unwrap();
            calls += 1;
            if result >= 0 {
                tags.insert(plan.str(exact_plan::StrId(result as u32)).to_owned());
            }
        }
    }
    if let Some(dir) = std::env::var_os("CLI_PACKAGE_TRACE") {
        if let Some(name) = std::thread::current().name() {
            if name.starts_with("packages::") || name.starts_with("package_designs::") || name.starts_with("package_icons::") {
                use std::io::Write;
                let path = std::path::Path::new(&dir).join(name);
                let mut file = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
                writeln!(file,"{calls}").unwrap();
            }
        }
    }
    tags
}
