#[test]
fn native_bytes() {
    assert_eq!(base64url_decode("YWJj").unwrap(), b"abc");
    assert!(native::constant_time_state_eq("a", "a"));
    assert_eq!(
        native::derive_pkce_verifier(b"abc"),
        "ungWv48Bz-pBQUDeXa4iI7ADYaOWF3qctBD_YfIAFa0"
    );
}

#[test]
fn public_error_redaction() {
    let exact_module_door::DoorError::Custom { code, message } = native::redacted(14) else {
        panic!()
    };
    assert_eq!(code, "RevocationFailed");
    assert_eq!(message, "OAuth operation failed with RevocationFailed");
}

#[test]
fn whitespace_matches_pinned_unicode() {
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        assert_eq!(crate::k::base_whitespace(c as u32).unwrap(), c.is_whitespace(), "{c:?}");
    }
}
