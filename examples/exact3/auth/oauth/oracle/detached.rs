// Additional public-interface probe, run in both scratch workspaces.
use exact_auth_oauth::*;
use exact_secrets::{CredentialLease, LeasedBackend, OAuthMemoryStore};
struct Transport;
impl TokenTransport for Transport {
    fn exchange(&self, url: &url::Url, form: &str) -> Result<TokenResponse, AuthError> {
        assert_eq!(url.as_str(), "https://example.test/token");
        if form.starts_with("grant_type=refresh_token&") {
            return Err(AuthError::InvalidConfig("fixture transport"));
        }
        if form.contains("&code=expired&") {
            let reply=TokenResponse::from_json(br#"{"access_token":"old-access","token_type":"Bearer","subject":"alice","issuer":"https://issuer.test","expires_in":1}"#)?;
            return Ok(reply.received_at(Some(std::time::Duration::ZERO)));
        }
        assert!(form.contains("&code=%EF%BF%BD&"));
        TokenResponse::from_json(br#"{"access_token":"fixture-access","refresh_token":"fixture-refresh","token_type":"Bearer","subject":"alice","issuer":"https://issuer.test"}"#)
    }
}
fn main() {
    {
        let records = OAuthMemoryStore::new();
        let lease = records.lease().unwrap();
        for (raw, answer) in [
            (
                r#"[1,"secret",0,2,"i","s",null,null]"#,
                Err(AuthError::CorruptSession),
            ),
            (r#"[1,"secret",0,2,"i","s",null,null,null]"#, Ok(2)),
        ] {
            lease.write_credential("auth.session", Some(raw)).unwrap();
            assert_eq!(committed_revision(&lease), answer);
        }
    }
    let store = OAuthMemoryStore::new();
    let cfg = AuthConfig {
        issuer: "https://issuer.test".into(),
        authorization_endpoint: "HTTPS://EXAMPLE.test:443/a/../sign?x=y z".into(),
        token_endpoint: "https://EXAMPLE.TEST:443/one/../token".into(),
        callback_uri: "notes:/login?from=home".into(),
        client_id: "client".into(),
        scopes: vec!["a".into(), "b".into()],
        access_secret: "auth.access".into(),
    };
    assert_eq!(callback_scheme(&cfg.callback_uri).unwrap(), "notes");
    assert_eq!(callback_scheme("ApP:/ok?view=1").unwrap(), "app");
    for raw in ["app", "ApP:/ok?%63ode=1", "app:/x?a=1&%61=2"] {
        assert_eq!(callback_scheme(raw), callback_scheme("https://example.org"));
    }
    cfg.validate().unwrap();
    // The raw fragment is in the next suffix window. Both typed URLs
    // must be refused before a socket can be requested.
    for (root, local, message) in [
        (
            "http://localhost",
            true,
            "Use a loopback HTTP token URL for the fixture.",
        ),
        ("https://example.test", false, "Use an HTTPS token URL."),
    ] {
        let url = url::Url::parse(&format!("{root}/{}#fragment", "x".repeat(65535))).unwrap();
        let result = if local {
            LoopbackHttpTransport.exchange(&url, "")
        } else {
            HttpsTokenTransport.exchange(&url, "")
        };
        assert_eq!(result.err(), Some(AuthError::InvalidConfig(message)));
    }
    let mut large = cfg.clone();
    large.callback_uri = format!("App:/x?source={}", "a".repeat(1 << 20));
    large.validate().unwrap();
    assert_eq!(callback_scheme(&large.callback_uri).unwrap(), "app");
    large.callback_uri.push_str("&%73ource=duplicate");
    assert_eq!(
        large.validate().unwrap_err(),
        callback_scheme("https://x").unwrap_err()
    );
    let mut split = cfg.clone();
    split.client_id = format!("{}é", " ".repeat(65535));
    split.scopes = vec![format!("{}日", "a".repeat(65535))];
    split.validate().unwrap();
    {
        let mut chunked = cfg.clone();
        chunked.scopes = vec![format!("{}日+/", "a".repeat(65535)), "two".into()];
        let mut live = AuthSessionController::new(chunked, &store, Transport).unwrap();
        for _ in 0..2 {
            let pending = live.begin_sign_in().unwrap();
            assert!(pending
                .authorize_url
                .ends_with(&format!("&scope={}%E6%97%A5%2B%2F+two", "a".repeat(65535))));
            assert!(live.cancel_sign_in(pending.nonce_generation));
        }
    }
    split.scopes[0].push(' ');
    assert!(matches!(
        split.validate(),
        Err(AuthError::InvalidConfig(
            "Configure OAuth scopes without whitespace or control characters."
        ))
    ));
    split.client_id.pop();
    assert!(matches!(
        split.validate(),
        Err(AuthError::InvalidConfig(
            "Configure a valid OAuth client ID without control characters."
        ))
    ));
    assert_eq!(
        callback_scheme("https://example.org"),
        Err(AuthError::InvalidConfig(
            "Use a custom callback scheme and omit OAuth parameters from its query."
        ))
    );
    assert_eq!(AuthOutcome::from(AuthError::Locked).code, "locked");
    let mut live = AuthSessionController::new(cfg, &store, Transport).unwrap();
    let p = live.begin_sign_in().unwrap();
    assert!(p
        .authorize_url
        .starts_with("https://example.test/sign?x=y%20z&response_type=code&"));
    assert!(p.authorize_url.ends_with("&scope=a+b"));
    live.complete_callback(
        p.nonce_generation,
        &format!("NOTES:/a/%2E./login?from=home&state={}&code=%ff", p.state),
    )
    .unwrap();
    assert_eq!(committed_revision(&store.lease().unwrap()), Ok(1));
    assert_eq!(live.snapshot().subject, "alice");
    let expired = live.begin_sign_in().unwrap();
    assert_eq!(
        live.complete_callback(
            expired.nonce_generation,
            &format!(
                "notes:/login?from=home&state={}&code=expired",
                expired.state
            )
        ),
        Err(AuthError::ExpiredToken)
    );
    assert_eq!(
        live.try_read_secret_for_header("auth.access")
            .unwrap()
            .as_deref(),
        Some("fixture-access")
    );
    {
        let _held = store.lease().unwrap();
        assert_eq!(
            live.try_read_secret_for_header("auth.access"),
            Err(AuthError::StorageBusy)
        );
    }
    let old = live.refresh().unwrap();
    assert_eq!((old.revision(), old.turn()), (1, 0));
    let p = live.begin_sign_in().unwrap();
    assert_eq!(old, live.refresh().unwrap());
    assert!(live.cancel_sign_in(p.nonce_generation));
    assert_eq!(
        live.refresh_access(),
        Err(AuthError::InvalidConfig("fixture transport"))
    );
    assert_eq!(old, live.refresh().unwrap());
    println!("detached: {old:?}");
}
