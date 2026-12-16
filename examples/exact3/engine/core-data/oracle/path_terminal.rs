
#[test]
fn cd_path_terminal() {
    use terminal_surface::{Sample, Samples, project};
    let mut data: Data<true, true, true, true> = Data::default();
    let initial = Sample::default();
    assert_eq!(initial.mode, "fullscreen");
    let mut b = exact_plan::builder::PlanBuilder::new(0, 0);
    let text = b.primitive(exact_plan::TypeKind::String);
    let record = b.record("Terminal", &[("mode", text)]);
    assert_eq!(project(b.plan(), record, &initial), Some(Value::record(vec![Value::str("fullscreen")])));
    assert_eq!(project(b.plan(), text, &initial), None);
    assert!(data.surface_rows().is_empty());
    assert_eq!(data.replace_terminal_surface(initial.clone()), None);
    let mut state = Samples::new(initial.clone(), project);
    state.link(0);
    data.terminal_surface = Some(Box::new(state));
    assert_eq!(data.surface_rows(), &[0]);
    data.terminal_surface.as_mut().unwrap().link(7);
    assert_eq!(data.surface_rows(), &[0,7]);
    let state = data.terminal_surface.as_ref().unwrap();
    assert!(state.contains(7));
    assert!(!state.contains(1));
    let mut sample = Sample {
        mode: "a".into(), images: "bc".into(), printed: "é\0".into(),
        log: u64::MAX, seq: (1 << 53)+1, colors: 255,
    };
    assert_eq!(data.replace_terminal_surface(initial.clone()), None);
    assert_eq!(data.replace_terminal_surface(sample.clone()), Some(initial.clone()));
    assert_eq!(data.replace_terminal_surface(sample.clone()), None);
    let old = sample.clone();
    sample.mode = "ab".into();
    sample.images = "c".into();
    assert_eq!(data.replace_terminal_surface(sample.clone()), Some(old));
    assert_eq!(data.terminal_surface.as_ref().unwrap().sample(), sample);
    terminal_reload::set_initial_terminal_surface(&mut data, initial.clone());
    assert_eq!(data.terminal_surface.as_ref().unwrap().sample(), initial);
}
