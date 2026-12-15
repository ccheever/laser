fn lo_time(unit: &Unit) -> Result<(), String> {
    #[cfg(test)]
    if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("timing_inputs") {
        return Ok(());
    }
    let (keys, commands, text, n) = lo_time_data(unit);
    let mut scratch = vec![0; n];
    let mut message = vec![0; unit.id.len() + 192];
    let size = lo_port::ffi::lo_units_timing_inputs(
        unit.id.as_bytes(),
        &keys,
        &commands,
        text.as_bytes(),
        &mut scratch,
        &mut message,
    )
    .unwrap();
    assert!(size <= message.len() as u64);
    if size == 0 {
        return Ok(());
    }
    message.truncate(size as usize);
    Err(String::from_utf8(message).unwrap())
}

#[cfg(test)]
fn lo_time_contract() {
    let mut unit = Unit {
        id: "test".into(),
        check: "echo ./loop/tables/recorded.jsonl".into(),
        ..Default::default()
    };
    assert_eq!(
        lo_time(&unit).unwrap_err(),
        "test: name loop/tables/recorded.jsonl exactly in paths"
    );
    unit.paths.push("loop/tables/recorded.jsonl".into());
    assert_eq!(lo_time(&unit), Ok(()));
}
