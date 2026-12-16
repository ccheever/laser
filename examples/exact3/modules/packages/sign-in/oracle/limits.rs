use native::{SignInEdge, SignInNativeHost};
use std::collections::BTreeSet;

struct Edge(String);
impl SignInEdge for Edge {
    fn present_apple(&mut self, _: &str, hash: &str) -> Result<SignInAssertion, SignInError> {
        Ok(SignInAssertion {
            provider: SignInProvider::Apple,
            user_id: self.0.clone(),
            identity_token: self.0.clone(),
            hashed_nonce: hash.into(),
            authorization_code: None,
        })
    }
    fn present_google(&mut self, _: &str, _: &str) -> Result<SignInAssertion, SignInError> {
        unreachable!()
    }
    fn apple_credential_state(&self, _: &str) -> AppleCredentialState {
        AppleCredentialState::Authorized
    }
    fn revoke_user(&mut self, _: &str) {}
    fn destroy(&mut self) {}
    fn is_destroyed(&self) -> bool {
        false
    }
}

fn limits(wide: &str) -> Value {
    use exact_module_door::lease::HostCoordinatorRegistry;
    use exact_module_door::{Binding, ModuleDoor, PermissionState, SessionGrants};
    let mut bytes = wide.len();
    if std::env::var_os("EXACT_WIDE_NONCE").is_some() {
        let text = String::from_utf8(vec![0; u32::MAX as usize + 1]).unwrap();
        bytes = text.len();
        assert_eq!(hash_nonce_sha256_hex(&text), Err(SignInError::InvalidNonce));
    }
    assert_eq!(hash_nonce_sha256_hex(wide), Err(SignInError::InvalidNonce));
    let mut grants = SessionGrants::default();
    grants.capabilities.insert("signin.apple".into());
    let mut d = ModuleDoor::new(14, 1, Target::Ios, vec![schema()], grants, false).unwrap();
    d.bind_package(
        PACKAGE_ID,
        "default",
        Binding::Real,
        BTreeSet::from(["apple".into()]),
        true,
        PermissionState::Granted,
    )
    .unwrap();
    let mut c = HostCoordinatorRegistry::default();
    let mut h = SignInNativeHost::new(
        Edge(wide.into()),
        wide,
        "google",
        BTreeSet::from([wide.into()]),
    );
    h.revoke_credential(wide);
    let refusal = format!(
        "{:?}",
        h.get_apple_credential_state(&mut d, &mut c, 1, wide)
            .unwrap_err()
    );
    assert!(refusal.contains("max_bytes 256"));
    let nonce = "fresh-apple-nonce-0123456789";
    let mut grants = BTreeSet::from([
        "a".repeat(65536),
        "b".repeat(65536),
        wide.to_owned(),
        "z".to_owned(),
    ]);
    let expected = hash_nonce_sha256_hex(nonce).unwrap();
    for id in &grants {
        assert_eq!(
            authorize_request(SignInProvider::Apple, Target::Ios, id, nonce, &grants).unwrap(),
            expected
        );
    }
    grants.remove(wide);
    assert!(matches!(
        authorize_request(SignInProvider::Apple, Target::Ios, wide, nonce, &grants),
        Err(SignInError::ClientIdGrantDenied { .. })
    ));
    let reply = h
        .sign_in_with_apple(&mut d, &mut c, 1, true, true, nonce)
        .unwrap_err();
    let reply = format!("{reply:?}");
    assert!(reply.contains("max_bytes 16384"));
    let state = h
        .get_apple_credential_state(&mut d, &mut c, 1, "small")
        .unwrap();
    assert_eq!(state, "authorized");
    // The edge always says Authorized, including after revoke_user.
    // The host's own fence must override that answer for just this ID.
    h.revoke_credential("small");
    let fence = h
        .get_apple_credential_state(&mut d, &mut c, 1, "small")
        .unwrap();
    let sibling = h
        .get_apple_credential_state(&mut d, &mut c, 1, "small2")
        .unwrap();
    assert_eq!(sibling, "authorized");
    h.destroy(&mut d, &mut c);
    json!({"fence":fence,"sibling":sibling,"state":state,"reply":reply,"refusal":refusal,"nonce_bytes":bytes,"user_bytes":wide.len()})
}
