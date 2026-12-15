fn lo_scope_step(step: &Step) -> u64 {
    #[cfg(test)]
    if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("game_step") {
        return 0;
    }
    let (keys, text) = super::lo_spans(step.assignments.iter().chain(&step.words));
    let (assignments, words) = keys.split_at(step.assignments.len());
    super::lo_port::ffi::lo_units_game_step(assignments, words, &text).unwrap()
}

#[cfg(test)]
pub(super) fn lo_scope_contract() {
    let step = Step {
        joined: None,
        assignments: vec!["CARGO_PROFILE_DEV_DEBUG=1".into()],
        words: "cargo test -p name -- -x"
            .split_whitespace()
            .map(str::to_string)
            .collect(),
    };
    assert_eq!(lo_scope_step(&step), 2 << 32 | 2);
}
