
// The CSS owner no longer calls the private Rust token API. Check the
// incremental token path against the public batch result after the suites.
#[cfg(test)]
#[test]
fn te_witness_native_tokens() {
    for text in ["a b", "a\u{301} א 12.00€", "あぁ-\r\n👩‍🎨"] {
        let rows = crate::work::finish(tokens(text, |_| true, &mut Default::default()));
        assert_eq!(rows[0].1.ch, text.chars().next().unwrap());
        let mut state = BreakState::default();
        let mut selected = Vec::new();
        for (i, &(byte, token)) in rows.iter().enumerate() {
            if state.allows(token, rows.get(i + 1).map(|p| p.1), rows.get(i + 2).map(|p| p.1)) {
                selected.push(byte);
            }
            state.push(token);
        }
        selected.push(text.len());
        let batch = opportunities(text, BreakState::default());
        assert_eq!(selected, batch.iter().map(|p| p.byte).collect::<Vec<_>>());
        assert_eq!(state, batch.last().unwrap().state);
    }
}
