use super::*;
use auth::*;
fn case(op: u32, args: &[&str], x: bool, y: bool, result: String) {
    let v = |i| lit(*args.get(i).unwrap_or(&""));
    bytes(format!("seam_test_auth(op: {op},s: {},b: {},c: {},d: {},e: {},x: {x},y: {y},edit dst: buf.as_mut_slice())",v(0),v(1),v(2),v(3),v(4)),result.as_bytes());
}
pub fn harvest() {
    for query in ["","&&","&&a%2Bb=%FF&b&c=+&=k&z=x=y&&","a=%F0%90%80%8a"] {
        let pairs=query_pairs(query).collect::<Vec<_>>();
        for i in 0..=pairs.len() {
            let (name,value)=pairs.get(i).cloned().unwrap_or_default();
            println!("seam_test_auth_next(query: {},i: {i},name: {},text: {},found: {})",lit(query),lit(name),lit(value),i<pairs.len());
        }
    }
    for spec in ["","auth.callback x:/cb","other\n auth.callback  a:/cb \n auth.callback b:/path\r\nfoo"]{
        let mut i=0;
        for item in callbacks(spec) {
            let start=i+spec[i..].find(&item).unwrap();
            println!("seam_test_auth_callback(spec: {},i: {i},expected: {start},word: {})",lit(spec),lit(&item));
            i=start+item.len();
        }
        println!("seam_test_auth_callback(spec: {},i: {i},expected: 0,word: {})",lit(spec),lit(""));
    }
    for raw in ["app:/cb","HTTPS://Me@HERE.Example/a","http://a:b@user@localhost:3000/"]{
        let url=Url::parse(raw).unwrap();
        let host=url.authority.unwrap_or_default();
        let scheme=raw.split_once(':').unwrap().0;
        bytes(format!("seam_auth_scheme(s: {},edit dst: buf.as_mut_slice())",lit(scheme)),url.scheme.as_bytes());
        let call=format!("seam_auth_authority(scheme: {},authority: {},present: {},edit dst: buf.as_mut_slice())",lit(&url.scheme),lit(host),url.authority.is_some());
        if let Some(origin)=url.origin(){bytes(call,origin.as_bytes())}else{println!("{call}==SEAM_NONE")}
        for grant in ["https://here.example","https:","http://localhost:3000","bad"]{
            println!("seam_test_auth_admit(grant: {},origin: {})=={}",lit(grant),lit(url.origin().unwrap_or_default()),origin_admits(grant,&url));
        }
    }
    let mut s = Session {
        url: "https://GOOD.example/auth?client_id=a+b&id_token_hint=secret&&request_uri=a%2F%00#xx"
            .into(),
        callback: "app:/cb".into(),
        state: "a b".into(),
        ephemeral: true,
        message: Some("ok".into()),
    };
    for input in [
        "",
        "a+b%20",
        "%ff%00",
        "a%%",
        "%C2%A9",
        "%F0%90%80%8a",
        "%F0%90%80",
        "x%E0%A1q",
        "%a%5",
        "%2B",
        "%25%2F",
    ] {
        case(0, &[input], false, false, decode(input))
    }
    for got in [
        "app:/cb?state=a+b&code=x",
        "app:/cb?%73tate=a%20b&error=x",
        "APP:/cb?state=a+b&code=x&error=",
        "app:/cb?state=a+b&state=a+b",
        "app:/cb?state=aa",
        "app:/cb?code=",
        "app:/cb#?state=a+b",
        "app:/cb?code=a&code=b",
        "app:/other",
        "app://id@h/cb",
        "app://h/cb",
        "bad",
        " app:/cb",
        "a:/cb",
        "app:/cb?state=+++",
    ] {
        case(
            1,
            &[&s.callback, &s.state, got],
            false,
            false,
            accept(&s, got).err().unwrap_or_default(),
        );
        case(
            1,
            &["", "", got],
            true,
            false,
            one_code_or_error(got).err().unwrap_or_default(),
        );
    }
    for input in [
        "{}",
        &s.to_json(),
        r#"{"url":"https://good.example/auth","url":"https://evil.example/steal","callback":"myapp:/cb","state":"s1"}"#,
    ] {
        case(
            5,
            &[input],
            false,
            false,
            Session::from_json(input)
                .map(|v| v.to_json())
                .unwrap_or_else(|e| e),
        );
    }
    let grant="auth.session https://good.example\nauth.callback app:/cb\nauth.callback http://127.0.0.1/cb";
    for back in [
        "app:/cb",
        "not a url",
        "http:/path",
        "app:/cb?foo",
        "https://x@host/url",
        "https://bad\\url",
        "http://127.0.0.1:3000/cb",
        "http://localhost:3000/.exact/auth/callback",
        "app:/x",
    ] {
        s.callback = back.into();
        for fixture in [None, Some("https://good.example")] {
            case(
                2,
                &[&s.url, back, &s.state, fixture.unwrap_or("")],
                true,
                false,
                s.summary_with(fixture),
            );
        }
        for (admitted, scope, web) in [
            (grant, None, None),
            (
                grant,
                Some("auth.session https://good.example"),
                Some("http://localhost:3000/"),
            ),
            (grant, Some("auth.session https://other"), None),
            (
                "auth.session https://good.example\nauth.callback not a url",
                None,
                None,
            ),
            ("", None, None),
        ] {
            case(
                3,
                &[
                    &s.url,
                    back,
                    admitted,
                    scope.unwrap_or(admitted),
                    web.unwrap_or(""),
                ],
                scope.is_some(),
                web.is_some(),
                check_grants(&s, admitted, scope, web)
                    .err()
                    .unwrap_or_default(),
            );
        }
        let body = s.to_json();
        case(
            5,
            &[&body],
            false,
            false,
            Session::from_json(&body)
                .map(|v| v.to_json())
                .unwrap_or_else(|e| e),
        );
    }
    s.callback = "app:/cb".into();
    for msg in [
        None,
        Some("".into()),
        Some("\n".into()),
        Some("é".repeat(400)),
        Some("a".repeat(501)),
    ] {
        s.message = msg;
        let body = s.to_json();
        case(
            5,
            &[&body],
            false,
            false,
            Session::from_json(&body)
                .map(|v| v.to_json())
                .unwrap_or_else(|e| e),
        );
    }
    for val in [
        grant,
        "auth.session",
        "auth.session https://foo/a",
        "auth.sessions bar",
        "auth.session http://hi/",
        "auth.session mailto:foo",
        "auth.callback https://x/cb\nauth.callback app:/r",
        "auth.callback http://127.0.0.1/r",
    ] {
        case(
            4,
            &[val],
            false,
            false,
            session_grant_refusal(val).unwrap_or_default(),
        );
        for web in [None, Some("https://example.test///")] {
            let call = format!(
                "seam_auth_carrier(spec: {},web: {},browser: {},edit dst: buf.as_mut_slice())",
                lit(val),
                lit(web.unwrap_or("")),
                web.is_some()
            );
            if let Some(out) = carrier_callback(val, web) {
                bytes(call, out.as_bytes())
            } else {
                println!("{call}==SEAM_NONE")
            }
        }
    }
    for raw in [
        "http://127.0.0.1:0/cb",
        "http://127.0.0.1:01/cb",
        "http://[::1]:80/cb",
        "HTTP://[::1]:65535/cb",
        "http://127.0.0.1:65536/cb",
        "http://127.0.0.1:1234/cb",
        "http://localhost:443/",
        "http://[::1]/",
        "https://a@b@HOST:42/path",
        "app:/cb",
        "bad",
    ] {
        let expected = loopback_callback(raw).map_or(0, |(h, p, path)| {
            ((raw.len() - path.len()) as u64) << 32 | (h.len() as u64) << 16 | p as u64
        });
        println!(
            "seam_auth_loopback(s: {},fixture: false,agent: false)=={expected}",
            lit(raw)
        );
        for agent in [false, true] {
            println!(
                "seam_auth_loopback(s: {},fixture: true,agent: {agent})=={}",
                lit(raw),
                declared_fixture(Some(raw.into()), agent).is_some() as u32
            )
        }
        let call = format!(
            "seam_auth_origin(s: {},edit dst: buf.as_mut_slice())",
            lit(raw)
        );
        if let Some(out) = Url::parse(raw).and_then(|u| u.origin()) {
            bytes(call, out.as_bytes())
        } else {
            println!("{call}==SEAM_NONE")
        }
    }
}
