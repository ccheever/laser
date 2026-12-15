#[test]
fn native_bytes() {
    assert_eq!(base64url_decode("YWJj").unwrap(), b"abc");
    assert!(native::constant_time_state_eq("a", "a"));
    assert_eq!(
        native::derive_pkce_verifier(b"abc"),
        "ungWv48Bz-pBQUDeXa4iI7ADYaOWF3qctBD_YfIAFa0"
    );
}
