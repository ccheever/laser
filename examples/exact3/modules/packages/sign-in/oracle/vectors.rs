use exact_pkg_sign_in::*;
include!("common.rs");
fn main() {
    assert_eq!(
        OPTIONAL_CONFIG_KEYS,
        &[("google", GOOGLE_IOS_CLIENT_ID_KEY)]
    );
    for (i, text) in [
        GOOGLE_SERVER_CLIENT_ID_KEY,
        OPTIONAL_CONFIG_KEYS[0].1,
        OPTIONAL_CONFIG_KEYS[0].0,
    ]
    .iter()
    .enumerate()
    {
        let n = text.len();
        println!("pub fn test_config{i}() -> bool:\n\tvar dst: FixedArray[u8,{n}]=fixed_new()\n\tif si_config(which: {i}, edit dst: dst.as_mut_slice())!={n}: return false\n\treturn base_compare(a: dst.as_slice(), b: b{text:?})==0");
    }
    reducers();
    extra();
    unbound();
    let mut seed = 11u32;
    let mut nonces: Vec<_> = include_str!("../src/tests.rs")
        .split('"')
        .filter(|s| s.starts_with("fresh-"))
        .map(String::from)
        .collect();
    for len in [0, 15, 16, 55, 56, 64, 128, 255, 256, 257] {
        nonces.push(
            (0..len)
                .map(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    (65 + (seed % 26) as u8) as char
                })
                .collect(),
        );
    }
    for (i, raw) in nonces.iter().enumerate() {
        let hash = hash_nonce_sha256_hex(raw);
        let code = if hash.is_ok() { 0 } else { 3 };
        println!("pub fn test_nonce{i}() -> bool:\n\tvar dst: FixedArray[u8,64]=fixed_new()\n\tif si_hash_nonce_sha256_hex(raw: b{raw:?}, edit dst: dst.as_mut_slice())!={code}: return false");
        if let Ok(h) = hash {
            println!("\tif base_compare(a: dst.as_slice(), b: b{h:?})!=0: return false")
        }
        println!("\treturn true");
    }
    let raw = "fresh-random-nonce-0123456789";
    let id = "com.example.signin";
    for p in [SignInProvider::Apple, SignInProvider::Google] {
        for t in Target::ALL {
            for (i, client) in [id, "ungranted-client-id", ""].into_iter().enumerate() {
                let v = authorize_request(p, t, client, raw, &[id.into()].into());
                let code = match v {
                    Ok(_) => 0,
                    Err(SignInError::UnsupportedOnTarget(_)) => 1,
                    Err(SignInError::ClientIdGrantDenied { .. }) => 2,
                    _ => panic!(),
                };
                println!("pub fn test_auth{p:?}{t:?}{i}() -> bool:\n\tvar dst: FixedArray[u8,64]=fixed_new()\n\treturn si_authorize_request(provider: {}, target: {}, client: b{client:?}, raw: b{raw:?}, grants: b\"\\x12\\x00\\x00\\x00{id}\", edit dst: dst.as_mut_slice())=={code}",p as u32,t as u32);
            }
        }
    }
    for (i, h) in ["0".repeat(64), hash_nonce_sha256_hex(raw).unwrap()]
        .into_iter()
        .enumerate()
    {
        let a = SignInAssertion {
            provider: SignInProvider::Apple,
            identity_token: String::new(),
            authorization_code: None,
            user_id: String::new(),
            hashed_nonce: h.clone(),
        };
        let code = if verify_assertion_nonce(raw, &a).is_ok() {
            0
        } else {
            4
        };
        println!("pub fn test_verify{i}() -> bool:\n\treturn si_verify_assertion_nonce(raw: b{raw:?}, expected: b{h:?})=={code}");
    }
}
fn unbound() {
    use native::{SignInEdge, UnboundSignInEdge};
    let mut edge = UnboundSignInEdge::default();
    for (i, r) in [edge.present_apple("", ""), edge.present_google("", "")]
        .into_iter()
        .enumerate()
    {
        let Err(SignInError::Unavailable(s)) = r else {
            panic!()
        };
        let n = s.len();
        println!("pub fn test_unbound{i}() -> bool:\n\tvar dst: FixedArray[u8,{n}]=fixed_new()\n\tif si_label(code: {}, edit dst: dst.as_mut_slice())!={n}: return false\n\treturn base_compare(a: dst.as_slice(), b: b{s:?})==0",7+i);
    }
}

fn extra() {
    let grants = ["alpha".to_owned(), "b\0c".to_owned(), String::new()].into();
    let raw = "éééééééé";
    let digest = authorize_request(
        SignInProvider::Google,
        Target::Android,
        "b\0c",
        raw,
        &grants,
    )
    .unwrap();
    let bytes = raw
        .bytes()
        .map(|b| format!("\\x{b:02x}"))
        .collect::<String>();
    println!("pub fn test_unicode() -> bool:\n\tvar dst: FixedArray[u8,64]=fixed_new()\n\tif si_authorize_request(provider: 1, target: 3, client: b\"b\\x00c\", raw: b\"{bytes}\", grants: b\"\\x00\\x00\\x00\\x00\\x05\\x00\\x00\\x00alpha\\x03\\x00\\x00\\x00b\\x00c\", edit dst: dst.as_mut_slice())!=0: return false\n\treturn base_compare(a: dst.as_slice(), b: b{digest:?})==0");
    assert!(matches!(
        authorize_request(SignInProvider::Apple, Target::Ios, "", raw, &grants),
        Err(SignInError::ClientIdGrantDenied { .. })
    ));
    println!("pub fn test_empty() -> bool:\n\tvar dst: FixedArray[u8,64]=fixed_new()\n\treturn si_authorize_request(provider: 0, target: 0, client: b\"\", raw: b\"{bytes}\", grants: b\"\\x00\\x00\\x00\\x00\", edit dst: dst.as_mut_slice())==2");
}
