fn wire() {
    use exact_auth_oauth::{AuthError, TokenResponse};
    let session = include_str!("../src/tests.rs");
    let valid = session
        .split("br#\"")
        .nth(1)
        .unwrap()
        .split("\"#")
        .next()
        .unwrap();
    let mut cases = vec![
        valid.to_owned(),
        valid.replace("Bearer", "Basic"),
        valid.replace("Bearer", "bEaReR"),
        String::new(),
        "{}".into(),
        r#"["xx",null,"alice","test",null,"BEARER"]"#.into(),
    ];
    for access in [
        "",
        "a",
        "access_1-",
        "b=/a",
        "==",
        "+/~._-==",
        "a b",
        "alice",
        "🦀",
        "a\\u0000",
    ] {
        cases.push(valid.replace("fixture-access", access));
    }
    for extra in [
        r#""refresh_token":"""#,
        r#""refresh_token":"alice""#,
        r#""subject":"bob""#,
        r#""ignored":[{"a":null}]"#,
        r#""expires_in":0"#,
        r#""expires_in":-1"#,
        r#""expires_in":18446744073709551615"#,
        r#""expires_in":18446744073709551616"#,
    ] {
        cases.push(format!("{{{extra},{}", &valid[1..]));
    }
    for (i, s) in cases.iter().enumerate() {
        let token = TokenResponse::from_json(s.as_bytes());
        println!("pub fn test_oa_wire_{i}() -> bool:\n  facets no_gc, fuel\n  var t: FixedArray[u64,7]=fixed_new()\n  var d: FixedArray[u8,256]=fixed_new()\n  let ok=oa_token(s: {},edit t: t.as_mut_slice(),edit dst: d.as_mut_slice())",bytes(s.as_bytes()));
        match token {
            Err(AuthError::InvalidTokenResponse) => println!("  return not ok"),
            Ok(token) => println!(
                "  return ok and t[4]=={} and t[5]=={}",
                token.expires_in().unwrap_or(0),
                token.expires_in().is_some() as u8
            ),
            _ => unreachable!(),
        }
    }
    let src = include_str!("../tests/refresh.rs");
    let dup = src
        .split("const DUPLICATE: &str = r#\"")
        .nth(1)
        .unwrap()
        .split("\"#")
        .next()
        .unwrap();
    let grant = br#"{"error":"invalid_grant"}"#;
    let mut list = vec![
        (400, dup.as_bytes()),
        (401, &b"<html>"[..]),
        (400, b"[\"invalid_grant\"]"),
        (400, b"\"invalid_grant\""),
        (
            400,
            b"{\"error\":\"invalid_grant\",\"error_description\":\"\xff\"}",
        ),
        (400, br#"{"error":"invalid_request"}"#),
        (400, br#"{"error":"invalid_grant","error":"invalid_grant"}"#),
        (401, br#"{"other":{"a":true},"err\u006fr":"invalid_grant"}"#),
        (401, b"not-json"),
    ];
    for status in [302, 399, 400, 401, 402, 403, 404, 407, 408, 429, 500, 503] {
        list.push((status, grant));
    }
    for (i, (status, s)) in list.into_iter().enumerate() {
        let expected = match TokenResponse::refusal(status, s) {
            AuthError::InvalidGrant => 26,
            AuthError::TokenHttp(n) => 65536 + u32::from(n),
            _ => unreachable!(),
        };
        println!("pub fn test_oa_refusal_{i}() -> bool:\n  facets no_gc, fuel\n  return oa_refusal(status: {status},s: {})=={expected}",bytes(s));
    }
}
