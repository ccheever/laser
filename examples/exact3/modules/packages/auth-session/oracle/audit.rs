use super::*;
#[test]
fn debug_variants() {
    use exact_pkg_local_server::LocalServerError as L;
    use AuthSessionError::*;
    for error in [
        Destroyed,
        Busy,
        UserActivationRequired,
        Cancelled,
        GrantDenied("x".into()),
        InvalidUrl("a".into()),
        StateMismatch {
            expected: "s".into(),
            actual: String::new(),
        },
        CallbackMismatch {
            expected: "c".into(),
            actual: "x".into(),
        },
        Unavailable("n".into()),
        Loopback(L::Destroyed),
        Loopback(L::NonLoopbackRefused("a".into())),
        Loopback(L::InvalidPipeName("b".into())),
        Loopback(L::InvalidSocketPath("c".into())),
        Loopback(L::InvalidArgument("e".into())),
        Loopback(L::Io("f".into())),
    ] {
        assert_eq!(native::message(&error), format!("{error:?}"));
    }
}
#[test]
fn bind_release() {
    let mut core = AuthSessionCore::default();
    let ctx = CallContext {
        session_id: 1,
        generation: 1,
        request_id: 1,
        owner: 1,
        origin: CallOrigin::App,
        user_activation: true,
        foreground: true,
        parent_lease: None,
        presentation_id: None,
    };
    let req = AuthSessionRequest {
        auth_url: "https://h".into(),
        callback_url: "".into(),
        state: "s".into(),
        ephemeral: false,
    };
    let grant = BTreeSet::from(["http://127.0.0.1/cb".to_string()]);
    let (url, addr) = core.begin(1, req, &grant, &ctx, Some("cb")).unwrap();
    assert_eq!(url, format!("http://{}/cb", addr.unwrap()));
    assert!(core.cancel(1));
}

// The Rust integration tests reach these through au_request. Exercise
// their independent ABI entries too when injecting skipped returns.
#[test]
fn direct_validators() {
    use native::{AuthSessionEdge, UnboundAuthSessionEdge};
    assert!(validate_auth_url("https://idp.example/auth").is_ok());
    assert!(validate_auth_url("http://other").is_err());
    assert!(callback_matches_grant(
        "http://localhost:5010/cb",
        "http://localhost/cb"
    ));
    assert!(!callback_matches_grant("app://cb", "app://other"));
    let mut edge = UnboundAuthSessionEdge::default();
    assert!(!edge.is_destroyed());
    edge.destroy();
    assert!(edge.is_destroyed());
}

#[test]
fn abi_extent_limits() {
    let max = u32::MAX as usize;
    assert_eq!(abi_size(&[max - 1, 1], 1, 0), Some(max));
    assert_eq!(abi_size(&[max, 1], 1, 0), None);
    assert_eq!(abi_size(&[usize::MAX], 6, 64), None);
    let end = (max - 64) / 6;
    assert_eq!(abi_size(&[end], 6, 64), Some(end * 6 + 64));
    assert_eq!(abi_size(&[end + 1], 6, 64), None);
}

#[test]
fn streamed_reply() {
    let input = "x".repeat(65535) + "🦋" + &"\0\n\"".repeat(30000);
    let reply = result(&input, true);
    assert_eq!(reply["callbackUrl"], input);
    assert_eq!(reply["ephemeral"], true);
}

#[test]
fn streamed_message() {
    use AuthSessionError::*;
    let s = "z".repeat(65535) + "🦋" + &"\0\n\"".repeat(30000);
    for error in [
        StateMismatch {
            expected: s.clone(),
            actual: s.clone(),
        },
        CallbackMismatch {
            expected: String::new(),
            actual: s.clone(),
        },
        Unavailable(s.clone()),
        Loopback(exact_pkg_local_server::LocalServerError::Io(s)),
    ] {
        assert_eq!(native::message(&error), format!("{error:?}"));
    }
}

#[test]
fn double_callback_bytes() {
    let env = StepEnv {
        now_ms: 0,
        target: Target::Ios,
        provider: "default".into(),
        grants: Default::default(),
        binding: exact_module_door::Binding::Double,
    };
    let input = ReducerInput::Call {
        request_id: 1,
        operation: "openAuthSession".into(),
        args: [
            ("callback".into(), "exactapp://auth/callback".into()),
            ("state".into(), "csrf-state-canonical-01".into()),
            ("ephemeral".into(), true.into()),
        ]
        .into(),
    };
    let (_, effects) = AuthSessionReducer.step(&AuthSessionReducer.initial_state(), &input, &env);
    let [ReducerEffect::Reply {
        result: Ok(value), ..
    }] = effects.as_slice()
    else {
        panic!("missing double reply")
    };
    assert_eq!(
        value["callbackUrl"],
        "exactapp://auth/callback?code=double-auth-code&state=csrf-state-canonical-01"
    );
}
