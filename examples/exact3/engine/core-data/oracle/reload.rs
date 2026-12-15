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
    let mut data: Data<true, true, true, true> = Data {
        resources: rows,
        ..Data::default()
    };
    let list = terminal_reload::extract_settled_resources(&data);
    assert_eq!(list[0].source, "read");
    assert_eq!(list[1].args, vec![Value::Number(3.)]);
    assert!(terminal_reload::drain_live_tickets(&data).is_empty());
    let mut sample = terminal_surface::Sample::default();
    sample.printed = "before boot".into();
    terminal_reload::set_initial_terminal_surface(&mut data, sample.clone());
    assert!(data.terminal_surface.is_none());
    data.terminal_surface = Some(Box::new(terminal_surface::Samples {
        sample: Default::default(),
        rows: vec![2],
        project: terminal_surface::project,
    }));
    terminal_reload::set_initial_terminal_surface(&mut data, sample.clone());
    assert_eq!(data.terminal_surface.as_ref().unwrap().sample, sample);
    let mut env = exact_core::layout_seam::LayoutEnv::default();
    env.viewport = [101., 202.];
    env.keyboard_height = 35.;
    let v = viewport::Sample::from_env(&env);
    assert_eq!(
        (v.points, v.keyboard_height, v.fold),
        (env.viewport, 35., env.fold)
    );
    println!(
        "CDV reload {} {} {} {}",
        list.len(),
        list[0].index,
        list[1].index,
        terminal_reload::queued_work_count(&data)
    );
}
