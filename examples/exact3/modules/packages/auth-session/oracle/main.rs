use exact_pkg_auth_session::*;
fn main() {
    println!("{}", serde_json::to_string(&schema()).unwrap());
    urls();
    for host in ["127.0.0.1", "[::1]", "localhost", "other"] {
        for port in ["0", "54321", "65535", "65536", "-1", "+80", "", "a"] {
            let cb = format!("http://{host}:{port}/auth/cb");
            let grant = format!("http://{host}/auth/cb");
            println!(
                "au_grant(callback: b{cb:?},grant: b{grant:?})=={}",
                callback_matches_grant(&cb, &grant)
            );
        }
    }
}
fn bytes(s: &str) -> String {
    let mut v = "b\"".to_owned();
    for &b in s.as_bytes() {
        if (32..127).contains(&b) && b != 34 && b != 92 {
            v.push(b as char)
        } else {
            v.push_str(&format!("\\x{b:02x}"))
        }
    }
    v.push('"');
    v
}
fn redirect(callback: &str, state: &str, url: &str) {
    use AuthSessionError::*;
    let (tag, actual, code, error) = match verify_callback_redirect(callback, state, url) {
        Ok(x) => (0, x.state, x.code, x.error),
        Err(CallbackMismatch { actual, .. }) => (7, actual, None, None),
        Err(StateMismatch { actual, .. }) => (6, actual, None, None),
        Err(InvalidUrl(m)) => (
            if m.contains("`state`") {
                17
            } else if m.contains("`code`") {
                18
            } else {
                19
            },
            String::new(),
            None,
            None,
        ),
        x => panic!("{x:?}"),
    };
    println!("au_check(cb: {},state: {},url: {},tag: {tag},actual: {},has_code: {},code: {},has_error: {},error: {})",bytes(callback),bytes(state),bytes(url),bytes(&actual),code.is_some(),bytes(code.as_deref().unwrap_or("")),error.is_some(),bytes(error.as_deref().unwrap_or("")));
}
fn urls() {
    for url in [
        "",
        "x",
        "http:///bad",
        "ftp://any",
        "HTTPS://idp.example/authorize",
        "http://localhost@evil.com/auth",
        "http://localhost:80@evil.com/auth",
        "http://127.0.0.1@evil.com/auth",
        "http://[::1]@evil.com/auth",
        "http://localhost.evil.com:8080/auth",
        "http://evil.example/auth",
        "https://user:pw@idp.exact.example/auth",
        "https://user@idp.exact.example/auth",
        "https://idp.exact.example/auth",
        "https://auth.exact.example/authorize",
        "https://idp.exact.example/a",
        "https://idp.exact.example/b",
        "http://127.0.0.1:8080/auth",
        "http://localhost/auth",
        "http://[::1]:65535",
        "http://[::2]",
        "http://[::1]extra",
        "http://[::1]:65536",
        "http://[::1",
        "http://[::1]",
        "Http://LoCaLhOsT:+9?q",
        "http://localhost:",
        "http://localhost:99:1",
        "https://foo\u{a0}bar",
        "https://\u{80}",
        "https://x#@",
        "https://x?@",
        "https://x\t",
        "https://x/path@x",
    ] {
        let t = match validate_auth_url(url) {
            Ok(()) => 0,
            Err(AuthSessionError::InvalidUrl(msg)) => {
                if msg.starts_with("auth URL must include") {
                    11
                } else if msg.starts_with("auth URL authority") {
                    12
                } else if msg.starts_with("non-loopback") {
                    13
                } else {
                    14
                }
            }
            _ => panic!(),
        };
        println!("au_url({})=={t}", bytes(url));
    }
    for (grant, cb) in [
        ("", ""),
        ("exactapp://cb", "exactapp://cb"),
        ("exactapp://cb", "evil://cb"),
        ("http://localhost", "http://localhost:0/"),
        ("http://localhost", "http://localhost:0"),
        ("http://localhost/cb", "http://localhost:88/xx"),
        ("http://localhost/cb", "http://127.0.0.1:42/cb"),
        ("http://localhostx", "http://localhost:8/x"),
        ("http://[::1]/ok", "http://[::1]:2/ok"),
    ] {
        println!(
            "au_grant(callback: {},grant: {})=={}",
            bytes(cb),
            bytes(grant),
            callback_matches_grant(cb, grant)
        );
    }
    for (cb, s, url) in [
        (
            "myapp://auth/callback",
            "state-1",
            "myapp://auth/callback?code=c&state=wrong-state",
        ),
        (
            "http://127.0.0.1/auth/cb",
            "state-dyn",
            "http://127.0.0.1:54321/auth/cb?code=c-dyn&state=state-dyn",
        ),
        (
            "http://127.0.0.1/cb",
            "s1",
            "http://127.0.0.1:5000/cb?state=evil&state=s1&code=c1",
        ),
        (
            "http://127.0.0.1/cb",
            "s1",
            "http://127.0.0.1:5000/cb?state=s1&code=c1&code=c2",
        ),
        (
            "http://127.0.0.1/cb",
            "   ",
            "http://127.0.0.1:5000/cb?state=%20%20%20&code=c1",
        ),
        (
            "cb",
            "a b",
            "cb?x&%73tate=a+b&&code=%c3%A9&error=a%2Bb#state=x",
        ),
        ("cb", "ü", "cb?state=ü&error&code="),
        ("cb", "\u{3000}", "cb?state=\u{3000}"),
        ("cb", "s", "cb#f?state=s#x"),
        ("cb", "s", "other?state=s"),
        ("cb", "s", "cb"),
        ("cb", "s", "cb?state=s&error=0&error=1"),
        ("cb", "s", "cb?state=s&code=%ff%f0%9f&error=%+a%3G%"),
        ("cb", "s", "cb?state= &code=hi"),
        ("cb", "s", "cb?state=x"),
        ("cb", "s", "cb?x=1&x=2&state=s&"),
        ("cb", "s", "cb?state=s&code=%00"),
    ] {
        redirect(cb, s, url)
    }
    for (state, query) in [
        (
            "csrf-token-42",
            "auth/cb?code=auth-code-9&state=csrf-token-42",
        ),
        (
            "expected-state-88",
            "auth/cb?code=after-preconnect&state=expected-state-88",
        ),
        ("expected-state-77", "favicon.ico"),
        ("expected-state-77", "auth/cb?code=fake&state=wrong"),
        (
            "expected-state-77",
            "auth/cb?code=real-77&state=expected-state-77",
        ),
    ] {
        redirect(
            "http://127.0.0.1:8080/auth/cb",
            state,
            &format!("http://127.0.0.1:8080/{query}"),
        );
    }
    let mut seed = 0x1172u32;
    for _ in 0..16 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        redirect(
            "cb",
            "s",
            &format!(
                "cb?state=s&code=%{:02x}%{:02x}",
                seed as u8,
                (seed >> 8) as u8
            ),
        );
    }
}
