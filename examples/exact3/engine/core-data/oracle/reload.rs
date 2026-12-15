#[test]
fn cd_trace_reload() {
    use exact_plan::TypesId;
    let rows = [
        "read",
        "exactViewport",
        "exactSurface",
        "other",
        "closed",
        "idle",
    ]
    .into_iter()
    .enumerate()
    .map(|(i, name)| Resource {
        name: name.into(),
        source: name.into(),
        ty: TypesId(0),
        context: 0,
        placeholder: Value::NONE,
        baked: None,
        args: vec![],
        gate: None,
        mount: None,
        held: Asked {
            asked: (i != 5).then(|| vec![Value::Number(i as f64)]),
            closed: i == 4,
            ..Default::default()
        },
        family: None,
        binding: 0,
        fetch: None,
    })
    .collect();
    let data: Data<true, true, true, true> = Data {
        resources: rows,
        ..Data::default()
    };
    let list = terminal_reload::extract_settled_resources(&data);
    println!(
        "CDV reload {} {} {} {}",
        list.len(),
        list[0].index,
        list[1].index,
        terminal_reload::queued_work_count(&data)
    );
}
