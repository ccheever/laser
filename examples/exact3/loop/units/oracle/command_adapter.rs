fn lo_command(command: &str, mut covered: impl FnMut(&str) -> bool) -> Result<(), String> {
    use crate::units::lo_port::ffi;
    #[cfg(test)]
    if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("command_step") {
        return Ok(());
    }
    let width = command.len() / 2 + 1;
    let mut words = vec![0; width];
    let mut state = vec![0; width + 7];
    let mut action = 0;
    loop {
        let reply =
            ffi::lo_units_command_step(action, command.as_bytes(), &mut words, &mut state).unwrap();
        if reply == 0 {
            return Ok(());
        }
        let at = state[0] as usize;
        let word = &command[at..at + state[1] as usize];
        if reply == 11 {
            action = if covered(word) { 1 } else { 2 };
            continue;
        }
        assert!((1..=10).contains(&reply));
        #[cfg(test)]
        if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("command_message") {
            return Err(String::new());
        }
        let emit =
            |out: &mut [u8]| ffi::lo_units_command_message(reply, word.as_bytes(), out).unwrap();
        let size = emit(&mut []);
        let mut bytes = vec![0; size as usize];
        assert_eq!(emit(&mut bytes), size);
        return Err(String::from_utf8(bytes).unwrap());
    }
}

#[cfg(test)]
pub(super) fn lo_command_contract() {
    let mut paths = Vec::new();
    let result = lo_command(
        "cargo test && bun test a/a.test.js b/b.spec.ts && npm test",
        |path| {
            paths.push(path.to_string());
            paths.len() < 2
        },
    );
    assert_eq!(paths, ["a/a.test.js", "b/b.spec.ts"]);
    assert_eq!(result.unwrap_err(),"blocking Bun tests need explicit test files; b/b.spec.ts is not a test file in the tree and the unit's inputs");
}
