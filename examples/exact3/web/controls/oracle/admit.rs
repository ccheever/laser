fn kind_code(node: u8, name: &str) -> u32 {
    if node != 2 {
        return u32::from(node);
    }
    match name {
        "button" => 0,
        "checkbox" => 2,
        "range" => 3,
        "select" => 4,
        "switch" => 5,
        "date" => 6,
        "time" => 7,
        _ => 8,
    }
}
fn capture_admission(plan: &Plan, answer: &Admission) {
    fn key(s: Source) -> (u8, usize, u32, u32) {
        match s {
            Source::Node(n) => (0, n, 0, 0),
            Source::Binding(n, k, i) => (1, n, k as u32, i as u32),
            Source::Handler(n, e) => (2, n, e as u32, 0),
            Source::Region(n) => (3, n, 0, 0),
            Source::Slot(n) => (4, n as usize, 0, 0),
            Source::Action(n) => (5, n as usize, 0, 0),
        }
    }
    let input = Input::describe(plan);
    let source = answer.source.map_or(0, |s| {
        input
            .origins
            .iter()
            .position(|o| o.map(key) == Some(key(s)))
            .unwrap()
    });
    let rules: Vec<Rule<'static>> = serde_json::from_str(include_str!("admission.json")).unwrap();
    let class = rules
        .iter()
        .position(|r| r.class == answer.decision.class)
        .unwrap();
    let mut expected = vec![
        class,
        source,
        answer.interactive as usize,
        answer.decision.awaited.is_some() as usize,
        answer.fields.len(),
        answer.frozen.len(),
    ];
    for (&i, &s) in &answer.fields {
        expected.extend([i, s as usize, answer.frozen.contains_key(&i) as usize]);
    }
    super::snapshot(serde_json::json!(["admit", input.words, expected]));
}
