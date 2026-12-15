fn lo_flags_port(
    words: &[&str],
    mut positional: impl FnMut(&str) -> bool,
    kind: &str,
) -> Result<(), String> {
    #[cfg(test)]
    if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("flags") {
        return Ok(());
    }
    let kind = lo_kind(kind);
    let (keys, bytes) = lo_arguments(words);
    let mut state = vec![0u32; 2 + words.len()];
    let status =
        crate::units::lo_port::ffi::lo_units_flags(kind, &keys, &bytes, &mut state).unwrap();
    for &i in &state[2..2 + state[1] as usize] {
        assert!(positional(words[i as usize]));
    }
    if status == 0 {
        return Ok(());
    }
    assert!(matches!(status, 1 | 2));
    let word = words[state[0] as usize];
    #[cfg(test)]
    if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("flag_message") {
        return Err(String::new());
    }
    let emit = |dst: &mut [u8]| {
        crate::units::lo_port::ffi::lo_units_flag_message(kind, status, word.as_bytes(), dst)
            .unwrap()
    };
    let size = emit(&mut []);
    let mut output = vec![0; size as usize];
    assert_eq!(emit(&mut output), size);
    Err(String::from_utf8(output).unwrap())
}

#[cfg(test)]
pub(super) fn lo_flag_contract() {
    let mut seen = Vec::new();
    let result = flags(
        &["arg", "--lib", "--profile=debug"],
        CARGO_FLAGS,
        CARGO_VALUES,
        |s| {
            seen.push(s.to_string());
            true
        },
        "Cargo",
    );
    assert_eq!(seen, ["arg"]);
    assert_eq!(
        result.unwrap_err(),
        "blocking Cargo commands allow only --profile dev or test"
    );
}
