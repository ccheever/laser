fn lo_trigger_compare() -> usize {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(root.join("present"), "").unwrap();
    let mut units = [Unit {
        id: "row".into(),
        paths: vec![String::new()],
        ..Default::default()
    }];
    let mut state = 0x5ca11ab1effu64;
    for i in 0..1_000_000 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let x = char::from_u32((state % 0x110000) as u32).unwrap_or('é');
        units[0].paths[0] = match i % 10 {
            0 => ".".into(),
            1 => "".into(),
            2 => "present".into(),
            _ => format!("missing-{x}"),
        };
        let observed = lo_check_triggers(root, &units);
        assert_eq!(observed, lo_trigger_reference(root, &units), "trial {i}");
    }
    1_000_000
}
