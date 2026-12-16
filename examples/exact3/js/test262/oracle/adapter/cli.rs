pub fn reply(path: &str, state: &State) -> String {
    encode_for(Some(path), state)
}
fn encode(state: &State) -> String {
    encode_for(None, state)
}
fn encode_for(path: Option<&str>, state: &State) -> String {
    let (a, b) = match state {
        State::Failed(s) | State::Trapped(s) | State::Unsupported(s) => (s.as_str(), ""),
        State::Refused(a, b) => (a.as_str(), b.as_str()),
        _ => ("", ""),
    };
    let p = path.unwrap_or("");
    let mut dst = vec![0; (p.len() + a.len() + b.len() + 32).min(u32::MAX as usize)];
    let n = crate::ffi::t262_reply(
        p.as_bytes(),
        path.is_some(),
        state.index() as u32,
        a.as_bytes(),
        b.as_bytes(),
        &mut dst,
    )
    .unwrap();
    assert_ne!(n, u32::MAX);
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
pub fn read_reply(path: &str, line: &str) -> Result<State, State> {
    let mut spans = [0; 3];
    let mut dst = vec![0; (path.len() + line.len() * 10 + 64).min(u32::MAX as usize)];
    let tag = crate::ffi::t262_read_reply(path.as_bytes(), line.as_bytes(), &mut spans, &mut dst)
        .unwrap();
    let [lo, hi, start] = spans.map(|i| i as usize);
    let a = || line[lo..hi].to_string();
    Ok(match tag {
        0 => State::Passed,
        1 => State::PassedStrict,
        2 => State::Failed(a()),
        3 => State::Refused(a(), line[start..].into()),
        4 => State::Trapped(a()),
        5 => State::TimedOut,
        6 => State::Unsupported(a()),
        7 | 8 => {
            assert!(lo <= dst.len());
            dst.truncate(lo);
            let trap = State::Trapped(String::from_utf8(dst).unwrap());
            if tag == 7 {
                return Err(trap);
            }
            trap
        }
        _ => unreachable!(),
    })
}
