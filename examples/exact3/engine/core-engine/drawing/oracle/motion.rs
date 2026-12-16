fn motions() {
    fn emit(plan: &Plan) {
        let mut bytes = Vec::new();
        let mut ends = vec![0];
        for s in plan.strings.iter() {
            bytes.extend_from_slice(s.as_bytes());
            ends.push(u32::try_from(bytes.len()).unwrap());
        }
        let base = *ends.last().unwrap();
        bytes.extend_from_slice(&plan.code);
        let mut rows = Vec::new();
        for b in plan.bindings.iter() {
            let at = base + b.expr.offset;
            rows.extend([
                ((b.kind as u32) << 16) | u32::from(b.id),
                at,
                at + b.expr.len,
            ]);
        }
        let ids = |v: Vec<u32>| {
            v.iter()
                .map(|n| n.to_string())
                .collect::<Vec<_>>()
                .join(",")
        };
        let hex = bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
        let presses = exact_core_link::press_feedback_bindings(plan)
            .map(|id| id.0)
            .collect();
        let animations = exact_core_link::animation_bindings(plan)
            .map(|id| id.0)
            .collect();
        println!(
            "motion {}:{}:{}:{}:{}",
            ids(rows),
            ids(ends),
            hex,
            ids(presses),
            ids(animations)
        );
    }
    let path = std::path::Path::new(env!("RUST_TREE")).join("apps/hello/app.contract");
    emit(&Plan::decode(&contract::compile_path(&path).unwrap().encode()).unwrap());
    let inputs = include_str!(concat!(
        env!("RUST_TREE"),
        "/engine/core-engine/tests/motion_press_keyframes.rs"
    ));
    for body in inputs.split("r##\"").skip(1) {
        let source = body.split_once("\"##").unwrap().0;
        emit(&Plan::decode(&contract::compile(source).unwrap().encode()).unwrap());
    }
}
