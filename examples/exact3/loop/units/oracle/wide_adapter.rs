fn lo_wide(units: &Units) -> (u64, Vec<String>) {
    use super::lo_port::ffi;
    #[cfg(test)]
    if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("wide") {
        return (0, vec![]);
    }
    let (rows, text) = lo_rows(units);
    let mut state = vec![0; 3 + 8 * units.units.len()];
    let status = ffi::lo_units_wide(
        &rows,
        text.as_bytes(),
        &lo_flags(units),
        cfg!(debug_assertions),
        &mut state,
    )
    .unwrap();
    assert_eq!(status, 0, "budget command sum failed");
    count_selection!(units.work.steps(state[1]));
    let errors = state[3..3 + state[2] as usize]
        .iter()
        .map(|&i| {
            #[cfg(test)]
            if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("wide_message") {
                return String::new();
            }
            let id = units.units[i as usize].id.as_bytes();
            let size = ffi::lo_units_wide_message(id, &mut []).unwrap();
            let mut bytes = vec![0; size as usize];
            assert_eq!(ffi::lo_units_wide_message(id, &mut bytes).unwrap(), size);
            String::from_utf8(bytes).unwrap()
        })
        .collect();
    (state[0], errors)
}

#[cfg(test)]
pub(super) fn lo_wide_contract() {
    let mut units = lo_empty();
    for ms in [1, 3, 3] {
        units.units.push(super::Unit {
            id: "a".into(),
            gate: Some(true),
            check: "real".into(),
            measured_ms: Some(ms),
            ..Default::default()
        });
    }
    assert_eq!(
        lo_wide(&units),
        (
            3,
            vec!["a: identical commands need identical measured_ms and budget_ms".into()]
        )
    );
}
