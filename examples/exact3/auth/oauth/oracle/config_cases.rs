fn config_cases() {
    use exact_auth_oauth::{callback_scheme, AuthConfig};
    let src = include_str!("../tests/session.rs")
        .split("fn config_cannot_admit")
        .nth(1)
        .unwrap();
    let fixture = |label: &str| {
        src.split(label)
            .nth(1)
            .unwrap()
            .split("] {")
            .next()
            .unwrap()
            .lines()
            .filter_map(|l| l.trim().strip_prefix('"')?.strip_suffix("\","))
            .collect::<Vec<_>>()
    };
    let mut cases = vec![];
    for s in fixture("for url in [") {
        for role in 0..3 {
            cases.push((role, s));
        }
    }
    for s in fixture("for uri in [") {
        cases.push((3, s));
    }
    for s in fixture("for name in [") {
        cases.push((7, s));
    }
    for s in [
        "notes:/x",
        "X-test://a/b?from=42",
        "x:/foo?st%61te=1",
        "x:/?a&a",
        "x:/?b=1&%62=2",
        "x:///",
        "a://",
        "notes:",
        "x://a:65536/x",
        "notes://x:0",
        " x:/x",
        "x://a@a",
        "x:/x#",
        "x:/x\\",
        "x:/x\t",
        "x:/x\u{a0}",
    ] {
        cases.push((3, s));
    }
    for s in [
        "https://x",
        "http://127.0.0.1",
        "https://[::1]:443",
        "http://localhost:0",
        "http://LOCALHOST:65535",
        "https://x?code=x",
        "https://x?code_challenge_method=plain",
        "https://x?a=b&&a",
        "https://x?response_type=1",
        "https://x?client_id=",
        "https://x?refresh_token=1",
    ] {
        for role in 0..3 {
            cases.push((role, s));
        }
    }
    let a = "a".repeat(64);
    let b = "a".repeat(65);
    for s in [
        "",
        "a",
        "a b",
        "é",
        "\u{a0}",
        "a\n",
        "a\u{85}",
        &a,
        &b,
        ".name",
        "auth.session",
        "ab/abc",
    ] {
        for role in 5..8 {
            cases.push((role, s));
        }
    }
    for (i, (role, s)) in cases.into_iter().enumerate() {
        let mut config = AuthConfig {
            issuer: "https://x".into(),
            authorization_endpoint: "https://x".into(),
            token_endpoint: "https://x".into(),
            client_id: "abc".into(),
            callback_uri: "x:/ok".into(),
            scopes: vec![],
            access_secret: "auth.access".into(),
        };
        match role {
            0 => config.issuer = s.into(),
            1 => config.authorization_endpoint = s.into(),
            2 => config.token_endpoint = s.into(),
            3 => config.callback_uri = s.into(),
            5 => config.client_id = s.into(),
            6 => config.scopes.push(s.into()),
            7 => config.access_secret = s.into(),
            _ => unreachable!(),
        }
        let ok = config.validate().is_ok();
        println!("pub fn test_oa_cfg_{i}() -> bool:\n  facets no_gc, fuel");
        if role > 3 {
            println!(
                "  return oa_field(s: {},role: {role})=={ok}",
                bytes(s.as_bytes())
            );
        } else {
            println!("  var buf: FixedArray[u8,512]=fixed_new()\n  let n=oa_url(s: {},role: {role},edit tmp: buf.as_mut_slice())",bytes(s.as_bytes()));
            if role == 3 && ok {
                let out = callback_scheme(s).unwrap();
                println!(
                    "  return n=={} and buf.as_slice().eq_at(0,{})",
                    out.len(),
                    bytes(out.as_bytes())
                );
            } else {
                println!("  return (n!=0)=={ok}");
            }
        }
    }
}
