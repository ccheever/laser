// The adapter redirects these crate-private methods too. Exercise them
// independently of the higher-level K routines that normally bypass them.
#[test]
fn integrated_helpers() {
    assert!(Grant::EnvRead("X".into()).admits(&Operation::EnvRead { name: "X".into() }));
    assert!(is_scheme_source("http:"));
    assert!(!is_scheme_source("https://example.test"));
    assert!(subsumes::host_has_empty_label("a..b"));
    assert!(subsumes::host_strictly_under("a.b.c", "b.c"));
    let mut state = sha256::Sha256::new();
    state.update_str("abc");
    state.update_u64(10);
    let input = [
        3_u64.to_le_bytes().as_slice(),
        b"abc",
        &10_u64.to_le_bytes(),
    ]
    .concat();
    assert_eq!(state.finalize(), sha256::sha256(&input));
}
