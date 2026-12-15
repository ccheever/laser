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
