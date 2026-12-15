// Both implementations run in one optimized process. The example root
// contains the adapter. The external crate is the stock Cargo library.
use super::*;
use exact_module_door::{Binding, CallContext, CallOrigin};
use exact_module_doubles::*;
const N: u32 = 1_000_000;

fn word(seed: &mut u64) -> u32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    (*seed >> 16) as u32
}
fn pick<'a>(seed: &mut u64, set: &[&'a str]) -> &'a str {
    set[word(seed) as usize % set.len()]
}
fn atom(seed: &mut u64, i: u32) -> String {
    let mut s = pick(
        seed,
        &[
            "",
            " ",
            "\t",
            "\n",
            "\r",
            "\0",
            "\u{85}",
            "\u{3000}",
            "\u{301}",
            "\u{200d}",
            "\u{10ffff}",
            "𐐷",
            "é",
            "a",
            "'",
            "\"",
            "\\",
            "a\r\nb",
            "🦀",
        ],
    )
    .to_owned();
    if i % 128 == 0 {
        s = "x".repeat([511, 512, 513, 4096][(i / 128 % 4) as usize]);
    } else if i % 4 == 1 {
        s.push(char::from_u32(word(seed) % 0x110000).unwrap_or('x'));
    } else if i % 4 == 2 {
        s.push((i >> 2) as u8 as char);
    }
    s
}
fn env() -> StepEnv {
    StepEnv {
        now_ms: 0,
        target: Target::Ios,
        provider: "default".into(),
        grants: Default::default(),
        binding: Binding::Double,
    }
}
fn context(i: u32) -> CallContext {
    CallContext {
        session_id: 1,
        generation: 1,
        owner: 1,
        request_id: 1,
        origin: if i % 3 == 0 {
            CallOrigin::App
        } else {
            CallOrigin::UserGesture
        },
        user_activation: i % 7 != 0,
        foreground: true,
        parent_lease: None,
        presentation_id: None,
    }
}
fn unicode() {
    let mut n = 0;
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        let mut buf = [0; 4];
        let bytes = c.encode_utf8(&mut buf).as_bytes();
        assert_eq!(
            k::au_request(b"https://a", b"x", bytes, b"x", &[1], true, false).unwrap() == 15,
            c.is_whitespace(),
            "U+{:X}",
            c as u32
        );
        n += 1;
    }
    println!("unicode {n}");
}
use exact_pkg_auth_session as rust;
pub fn run() {
    unicode();
    let mut seed = 0x1172;
    let env = env();
    let mut initial = rust::AuthSessionReducer.initial_state();
    let mut n = 0;
    for i in 0..N {
        let text = atom(&mut seed, i);
        let e = AuthSessionError::StateMismatch {
            expected: text.clone(),
            actual: format!("{}{}", text, i),
        };
        assert_eq!(native::message(&e), format!("{e:?}"), "debug {i} {text:?}");
        let host = pick(
            &mut seed,
            &[
                "127.0.0.1",
                "localhost",
                "LOCALhost",
                "[::1]",
                "::1",
                "[::1",
                "x",
                "user@host",
                "",
                &text,
            ],
        );
        let scheme = pick(
            &mut seed,
            &["http", "http", "HTTP", "https", "hTtPs", "ftp", "", &text],
        );
        let port = pick(
            &mut seed,
            &[
                "0", "65535", "65536", "1", "-1", "+80", "+", "", ":1", "0123456", &text,
            ],
        );
        let path = pick(&mut seed, &["", "/", "/cb", "?", "#", "/@", "/@cb", &text]);
        let port_no = i as u16;
        let addr = SocketAddr::from(([127, 0, 0, 1], port_no));
        let normalize = i % 2 == 0;
        let slash = if normalize && !path.starts_with('/') {
            "/"
        } else {
            ""
        };
        assert_eq!(
            loop_url(addr, path, normalize),
            format!("http://127.0.0.1:{port_no}{slash}{path}"),
            "loopback {i} {path:?}"
        );
        let base = format!("{scheme}://{host}");
        let url = if i % 9 == 0 {
            text.clone()
        } else if i % 3 == 0 {
            format!("{base}{path}")
        } else {
            format!("{base}:{port}{path}")
        };
        assert_eq!(
            format!("{:?}", validate_auth_url(&url)),
            format!("{:?}", rust::validate_auth_url(&url)),
            "url {i} {url:?}"
        );
        let grant = format!("http://{host}{path}");
        let callback = if i % 4 == 0 {
            grant.clone()
        } else {
            format!("http://{host}:{port}{path}")
        };
        assert_eq!(
            callback_matches_grant(&callback, &grant),
            rust::callback_matches_grant(&callback, &grant),
            "grant {i} {callback:?} {grant:?}"
        );
        let state = if i % 3 == 0 {
            text.clone()
        } else {
            "s".to_owned()
        };
        let grants = BTreeSet::from([grant, "app://cb".to_owned()]);
        let req = AuthSessionRequest {
            auth_url: url.clone(),
            callback_url: callback.clone(),
            state: state.clone(),
            ephemeral: i % 2 == 0,
        };
        let original = rust::AuthSessionRequest {
            auth_url: url,
            callback_url: callback.clone(),
            state: state.clone(),
            ephemeral: req.ephemeral,
        };
        let ctx = context(i);
        let expected = rust::validate_request(&original, &grants, &ctx);
        let got = validate_request(&req, &grants, &ctx);
        assert_eq!(
            format!("{got:?}"),
            format!("{expected:?}"),
            "request {i} {req:?} {grants:?}"
        );
        let key = pick(
            &mut seed,
            &[
                "state", "%73tate", "code", "error", "state+", "", "%", &text,
            ],
        );
        let join = pick(&mut seed, &["&", "&&", ";", "#", "?", "="]);
        let escaped = format!(
            "%{:02x}%{:02X}%{:02x}",
            i as u8,
            word(&mut seed) as u8,
            word(&mut seed) as u8
        );
        let val = pick(
            &mut seed,
            &[
                &text, &escaped, "", "+", "%", "%+a", "%FE", "%f0%80", "%00", "%26%3D", "s",
            ],
        );
        let start = if i % 17 == 0 { "other" } else { "app://cb" };
        let redirect =
            format!("{start}?state={state}{join}{key}={val}&code={escaped}&error={text}#end");
        let r = rust::verify_callback_redirect("app://cb", &state, &redirect);
        let a =
            verify_callback_redirect("app://cb", &state, &redirect).map(|r| native::project(&r));
        assert_eq!(
            format!("{a:?}"),
            format!("{r:?}"),
            "redirect {i} {state:?} {redirect:?}"
        );
        let publication = AuthSessionResult {
            callback_url: redirect.clone(),
            state: state.clone(),
            code: (i % 2 == 0).then(|| text.clone()),
            error: (i % 3 == 0).then(|| val.to_owned()),
        };
        assert_eq!(
            native::project(&publication),
            publication,
            "publication {i}"
        );
        let mut dst = vec![0; callback.len() + state.len() + 32];
        let size = k::au_double(callback.as_bytes(), state.as_bytes(), &mut dst).unwrap();
        assert_eq!(
            &dst[..size as usize],
            format!("{callback}?code=double-auth-code&state={state}").as_bytes(),
            "double {i}"
        );
        let operation = if i % 4 == 0 {
            text.clone()
        } else {
            "openAuthSession".into()
        };
        let input = ReducerInput::Call {
            request_id: i.into(),
            operation,
            args: BTreeMap::from([
                ("callback".into(), json!(callback)),
                ("state".into(), json!(state)),
                ("ephemeral".into(), json!(req.ephemeral)),
            ]),
        };
        initial.session["inFlight"] = if i % 5 == 0 { json!(i) } else { json!(null) };
        assert_eq!(
            AuthSessionReducer.step(&initial, &input, &env),
            rust::AuthSessionReducer.step(&initial, &input, &env),
            "{i} {input:?}"
        );
        assert_eq!(
            result(&text, req.ephemeral),
            json!({"callbackUrl":text,"ephemeral":req.ephemeral}),
            "{i} {text:?}"
        );
        n += 1;
    }
    println!("loopback {n}\npublication {n}\ndouble {n}\ndebug {n}\nurl {n}\ngrant {n}\nrequest {n}\nredirect {n}\nreducer {n}\nreply {n}");
}
