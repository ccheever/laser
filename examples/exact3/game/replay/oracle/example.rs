#[path = "examples/replay_wasm.rs"]
mod example;
fn example_cases() {
    let tests = cases::cases();
    assert_eq!(example::replay_cases() as usize, tests.len());
    for (i, c) in tests.iter().enumerate() {
        let actual = example::replay_case(i as u32);
        assert_eq!(actual, example::replay_case_expected(i as u32));
        let mut w = exact_game_data::Writer::new();
        w.u32(actual);
        w.u32(example::replay_case_text(i as u32));
        w.u64(c.bytes.len() as u64);
        w.raw(c.code.as_bytes());
        if c.bytes.len() <= 4096 {
            w.raw(&c.bytes);
        }
        vector("example", w.as_bytes());
        if c.text {
            // These two cases replace the u8 element by a zero-width array.
            let s = std::str::from_utf8(&c.bytes).unwrap();
            let n = s
                .split_whitespace()
                .find(|&s| s == "4294967295" || s == "4294967296")
                .unwrap();
            let mut data = actual.to_le_bytes().to_vec();
            data.extend(n.as_bytes());
            vector("sequence", &data);
        }
    }
    let bytes = cases::unhex(include_str!("legacy-input.capsule.hex"));
    let c = Capsule::decode(&bytes).unwrap();
    let t = c.to_text().unwrap();
    let mut replay =
        exact_game_replay::Replay::open::<example_game::Legacy>(&c, Identity::default()).unwrap();
    replay.step_to(c.end_tick()).unwrap();
    words(
        "legacy",
        &[
            example::replay_names() as u64,
            u64::from(Capsule::from_text(&t).unwrap().encode() == bytes),
            c.end_tick().0,
            replay.sim().hash(),
            example::replay_legacy_code() as u64,
            example::replay_legacy(),
        ],
    );
}
#[path = "tests/legacy/game.rs"]
mod example_game;
fn limits() {
    for (i, growth) in [
        cases::Growth::Boundaries,
        cases::Growth::Frames,
        cases::Growth::Saves,
    ]
    .into_iter()
    .enumerate()
    {
        let expected = example::replay_limit(i as u32);
        let (code, end) = cases::across_limit(growth, false).unwrap();
        let mut row = expected.to_le_bytes().to_vec();
        row.extend(end.to_le_bytes());
        row.extend(code.as_bytes());
        vector("limit", &row);
    }
    let mut start = example::replay_start_limit().to_le_bytes().to_vec();
    start.extend(cases::over_limit_start().unwrap().as_bytes());
    vector("start", &start);
}
