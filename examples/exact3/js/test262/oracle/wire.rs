mod wire {
    use super::State;
    include!("adapter/cli.rs");
    pub fn without_path(s: &State) -> String {
        encode(s)
    }
}
fn check_wire(s: &str, i: usize) {
    use exact_js_test262::cli::*;
    let path = "a";
    let tag = State::NAMES[i % 7];
    let line = match i % 4 {
        0 => format!("a\t{tag}\t{s}\t{s}"),
        1 => format!("a\t{s}"),
        2 => s.to_string(),
        _ => format!("a\t{tag}"),
    };
    assert_eq!(
        wire::read_reply(path, &line),
        read_reply(path, &line),
        "{line:?}"
    );
    let state = State::Refused(line.clone(), s.into());
    let encoded = reply(path, &state);
    assert_eq!(wire::reply(path, &state), encoded, "{line:?}");
    assert_eq!(wire::without_path(&state), &encoded[2..]);
}
fn wire_cases() {
    use exact_js_test262::cli::*;
    for (i, state) in [
        State::Passed,
        State::PassedStrict,
        State::Failed("bad\r\n1".into()),
        State::Refused("abc\td".into(), "y\nz".into()),
        State::Trapped("🔥".into()),
        State::TimedOut,
        State::Unsupported("x".into()),
    ]
    .iter()
    .enumerate()
    {
        let path = "test/a.js";
        let line = reply(path, state);
        let (a, b) = match state {
            State::Failed(s) | State::Trapped(s) | State::Unsupported(s) => (s.as_str(), ""),
            State::Refused(c, s) => (c.as_str(), s.as_str()),
            _ => ("", ""),
        };
        println!("pub fn test_wire_{i}() -> bool:\n\tvar d: FixedArray[u8,128]=fixed_new()\n\tvar r: FixedArray[u32,3]=fixed_new()\n\tlet n=t262_reply(path:{},with_path:true,tag:{i},a:{},b:{},edit dst:d.as_mut_slice())",bytes(path),bytes(a),bytes(b));
        println!("\tif not t262_eq(a:d.as_slice().take(n),b:{}): return false\n\treturn t262_read_reply(path:{},line:{},edit spans:r.as_mut_slice(),edit dst:d.as_mut_slice())=={i}",bytes(&line),bytes(path),bytes(&line));
    }
    for (i, line) in [
        "test/a.js\tpassed",
        "passed",
        "",
        "test/b.js",
        "test/b.js\tbad\n\x01\u{301}",
        "x\"\\\r\0",
    ]
    .iter()
    .enumerate()
    {
        let state = read_reply("test/b.js", line);
        let tag = if state.is_err() { 7 } else { 8 };
        let State::Trapped(msg) = state.unwrap_or_else(|s| s) else {
            unreachable!()
        };
        println!("pub fn test_wire_error_{i}() -> bool:\n\tvar d: FixedArray[u8,192]=fixed_new()\n\tvar r: FixedArray[u32,3]=fixed_new()\n\tlet n=t262_read_reply(path:b\"test/b.js\",line:{},edit spans:r.as_mut_slice(),edit dst:d.as_mut_slice())\n\treturn n=={tag} and t262_eq(a:d.as_slice().take(r[0]),b:{})",bytes(line),bytes(&msg));
    }
}
