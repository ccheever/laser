include!("wide_cases.rs");

#[allow(dead_code)]
mod adapted {
    include!("adapted_build.rs");
    pub(super) fn chunked(a: &str, b: &str, limit: u32) -> Option<[u32; 4]> {
        changed_with_limit("app.contract", a, b, limit).and_then(|v| v.range)
    }
}

// Lend one repeated page to the production state machine. This really
// scans 2^32 equal bytes before the mismatch, then counts the old text.
// The release oracle narrows the old byte column before adding one.
fn wide_changes() -> Value {
    use exact_session_host::BuildInput;
    let mut cases = 0;
    for &(a, b) in WINDOWS {
        let expected = BuildInput::changed("app.contract", a, b).and_then(|v| v.range);
        for limit in 1..=12 {
            assert_eq!(
                adapted::chunked(a, b, limit),
                expected,
                "{a:?} {b:?} {limit}"
            );
            cases += 1;
        }
    }
    let big = "x".repeat(1 << 20);
    let a = format!("{big}🌳\nabc");
    let b = format!("{big}🌷\nabc");
    assert_eq!(
        adapted::changed("f", &a, &b).unwrap().range,
        BuildInput::changed("f", &a, &b).unwrap().range
    );
    let len = (1u64 << 32) + 1;
    let mut state = k::SwChange::default();
    let mut span = [0; 4];
    let mut op = k::sw_change_begin(&mut state, len, len, big.len() as u32, &mut span).unwrap();
    let mut scanned = 0u64;
    let mut calls = 0;
    while op == 3 || op == 4 {
        calls += 1;
        assert!(calls < 10000);
        let n = state.width as usize;
        let old = &big.as_bytes()[..n];
        let new = if op == 4 {
            &[][..]
        } else if state.b == len - 1 {
            b"y"
        } else {
            old
        };
        assert!(state.a + n as u64 <= len && (op == 4 || state.b + n as u64 <= len));
        if op == 4 {
            scanned += n as u64;
        }
        op = k::sw_change_feed(&mut state, old, new, &mut span).unwrap();
    }
    assert_eq!((op, span, scanned), (1, [1, 1, 1, 2], len));
    serde_json::json!({"window_cases":cases,"old_bytes_counted":scanned,"requests":calls,"range":span})
}
