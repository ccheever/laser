fn generate<'a>(
    i: usize,
    x: u64,
    name: &'a str,
    state: &mut ReducerState,
    v: Value,
    t: Target,
) -> (u32, &'a str, Value) {
    let provider = if x & 2 == 0 {
        SignInProvider::Google
    } else {
        SignInProvider::Apple
    };
    let mut out = [0; 1024];
    let a = k::si_assertion(provider as u32, name.as_bytes(), name.as_bytes(), &mut out).unwrap();
    let json = json!({"identityToken":name,"userId":name,"provider":provider});
    assert_eq!(
        &out[..a as usize],
        json.to_string().as_bytes(),
        "case {i} {name:?}"
    );
    let mut digest = [0; 64];
    let raw =
        "x".repeat([0, 15, 16, 55, 56, 255, 256, 257, i % 270][i % 9].saturating_sub(name.len()));
    let nonce = if i % 3 == 0 { raw } else { raw + name };
    let expected = hash_nonce_sha256_hex(&nonce);
    let status = k::si_hash_nonce_sha256_hex(nonce.as_bytes(), &mut digest).unwrap();
    match &expected {
        Ok(s) => {
            assert_eq!(status, 0);
            assert_eq!(&digest, s.as_bytes())
        }
        Err(SignInError::InvalidNonce) => assert_eq!(status, 3),
        _ => unreachable!(),
    }
    let grants = [name.to_owned()].into();
    let client = match i % 4 {
        0 => "",
        1 => "other",
        _ => name,
    };
    let f = [
        u32::try_from(name.len()).unwrap().to_le_bytes().as_slice(),
        name.as_bytes(),
    ]
    .concat();
    let auth = authorize_request(provider, t, client, &nonce, &grants);
    let actual = k::si_authorize_request(
        provider as u32,
        t as u32,
        client.as_bytes(),
        nonce.as_bytes(),
        &f,
        &mut digest,
    )
    .unwrap();
    let code = match auth {
        Ok(s) => {
            assert_eq!(s.as_bytes(), &digest);
            0
        }
        Err(SignInError::UnsupportedOnTarget(_)) => 1,
        Err(SignInError::ClientIdGrantDenied { .. }) => 2,
        Err(SignInError::InvalidNonce) => 3,
        _ => unreachable!(),
    };
    assert_eq!(actual, code, "case {i} {nonce:?} {client:?}");
    let token = if x & 1 == 0 {
        expected.unwrap_or_default()
    } else {
        name.to_owned()
    };
    let assertion = SignInAssertion {
        provider,
        identity_token: String::new(),
        authorization_code: None,
        user_id: name.to_owned(),
        hashed_nonce: token,
    };
    let code = match verify_assertion_nonce(&nonce, &assertion) {
        Ok(()) => 0,
        Err(SignInError::InvalidNonce) => 3,
        Err(SignInError::NonceMismatch) => 4,
        _ => unreachable!(),
    };
    assert_eq!(
        k::si_verify_assertion_nonce(nonce.as_bytes(), assertion.hashed_nonce.as_bytes()).unwrap(),
        code,
        "case {i} {nonce:?}"
    );
    state.durable = json!({"a":name,"appleState":v,"z":x});
    (
        1,
        [
            "signInWithApple",
            "getAppleCredentialState",
            "signInWithGoogle",
            name,
        ][i % 4],
        v,
    )
}
