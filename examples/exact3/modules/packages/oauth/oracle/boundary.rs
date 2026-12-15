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
