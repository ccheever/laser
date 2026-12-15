fn dispatch_vectors() {
    use exact_core_engine::CoreEngine;
    use exact_engine_api::{Engine, Verdict};
    use exact_plan::EventKind;
    let input = include_str!("development.rs");
    let text = input
        .split("fn compiled_engine_reads_screen_state_scene_and_exclusions()")
        .nth(1)
        .unwrap()
        .split("r#\"")
        .nth(1)
        .unwrap()
        .split("\"#")
        .next()
        .unwrap();
    let path = std::env::temp_dir().join("snapshot_app");
    std::fs::create_dir_all(&path).unwrap();
    let file = path.join("app.contract");
    std::fs::write(&file, text).unwrap();
    let mut engine = CoreEngine::from_app(&file, 1).unwrap();
    let send =
        |engine: &mut CoreEngine, open: bool, by_name: bool, name: &str, node: u32, known: bool| {
            let result = if by_name {
                engine.dispatch_test_id_event(name, EventKind::Press, None)
            } else {
                engine.dispatch_node_event(node, EventKind::Press, None)
            };
            let expected = match result {
                Ok(()) => 0,
                Err(ref e) if e == "session ended" => 1,
                Err(ref e) if e == &format!("unknown node {node}") => 2,
                Err(ref e) if e == &format!("unknown testId `{name}`") => 3,
                Err(e) => panic!("unexpected {e}"),
            };
            println!(
                "{}",
                json!([
                    "dispatch",
                    open as u32,
                    known as u32,
                    by_name as u32,
                    expected
                ])
            );
        };
    for live in [false, true] {
        if live {
            engine.open("/").unwrap();
        }
        send(&mut engine, live, false, "", u32::MAX, false);
        send(&mut engine, live, true, "absent", 0, false);
        assert_eq!(engine.land_due_now(), (Verdict::Accepted, None));
        println!("{}", json!(["landing", live as u32, 5, 0]));
    }
    let view = engine.style_snapshot().unwrap();
    let node = view.find_by_test_id("bump").unwrap();
    send(&mut engine, true, true, "bump", 0, true);
    send(&mut engine, true, false, "", node, true);
    assert_eq!(
        engine.style_snapshot().unwrap().slot("count"),
        Some(&Value::Number(2.))
    );
}
