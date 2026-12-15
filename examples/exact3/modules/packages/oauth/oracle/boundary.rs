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
        assert_eq!(
            crate::k::base_whitespace(c as u32).unwrap(),
            c.is_whitespace(),
            "{c:?}"
        );
    }
}

#[test]
fn reducer_epoch_overflow() {
    let mut state = OAuthReducer.initial_state();
    state.session["epoch"] = serde_json::json!(u64::MAX);
    for op in ["refresh", "signIn"] {
        let env = StepEnv {
            now_ms: 123456,
            target: Target::Ios,
            provider: "default".into(),
            grants: BTreeSet::new(),
            binding: exact_module_door::Binding::Real,
        };
        let input = ReducerInput::Call {
            request_id: 2,
            operation: op.into(),
            args: BTreeMap::new(),
        };

        let step = std::panic::catch_unwind(|| OAuthReducer.step(&state, &input, &env));
        if op == "refresh" {
            assert_eq!(step.unwrap().0.session["epoch"], u64::MAX);
        } else {
            assert_eq!(step.is_err(), cfg!(debug_assertions));
            if let Ok((next, _)) = step {
                assert_eq!(next.session["epoch"], 0);
            }
        }
    }
}

#[test]
fn claim_error_details() {
    let check = |bytes: &[u8]| {
        let token = format!("h.{}.s", base64url_encode(bytes));
        validate_id_token_claims(&token, "x", "a", None, 0, 0).unwrap_err()
    };
    assert!(
        matches!(check(br#"{"iss":"x","i\u0073s":"wr\u00f6ng"}"#), OAuthError::IssuerMismatch {actual:Some(v),..} if v=="wröng")
    );
    assert!(matches!(
        check(br#"{"iss":true}"#),
        OAuthError::IssuerMismatch { actual: None, .. }
    ));
    assert!(matches!(
        check(br#"{"iss":"x","aud":"a","exp":-7}"#),
        OAuthError::TokenExpired { exp: -7, now: 0 }
    ));
}
