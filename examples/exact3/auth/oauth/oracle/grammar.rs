// Seeded grammar comparisons link the unmodified crate and the K archive.
use exact_auth_oauth::{callback_scheme, committed_revision, AuthConfig, AuthError, TokenResponse};
use exact_secrets::{CredentialLease, LeasedBackend, OAuthMemoryStore};
include!(concat!(env!("K_ABI"), "/oauth.rs"));
struct Rng(u64);
impl Rng {
    fn word(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize
    }
    fn one<'a>(&mut self, options: &'a [&'a str]) -> &'a str {
        options[self.word() % options.len()]
    }
    fn damage(&mut self, s: &mut Vec<u8>) {
        let n = self.word() % s.len();
        match self.word() % 16 {
            0 => s.truncate(n),
            1 => s[n] = self.word() as u8,
            2 => s.push(b'\n'),
            3 => s[n] = 0,
            _ => (),
        }
    }
}
fn validate_window(
    s: &str,
    role: u32,
    tmp: &mut [u8],
    decoded: &mut [u8],
    mapped: &mut [u8],
) -> bool {
    let n = ffi::oa_validation_room(s.as_bytes(), role).unwrap() as usize;
    n != 0
        && ffi::oa_validate_url(
            s.as_bytes(),
            role,
            &mut tmp[..n],
            &mut decoded[..n],
            &mut mapped[..n],
        )
        .unwrap()
}
fn main() {
    let mut r = Rng(0xd14a_6775_bc93_9919);
    let mut tmp = vec![0; 4096];
    let mut words = [0; 12];
    let mut decoded = vec![0; 4096];
    let mut mapped = vec![0; 4096];
    let mut endpoint = vec![0; 4096];
    let mut sizes = [0; 2];
    let store = OAuthMemoryStore::new();
    let lease = store.lease().unwrap();
    let mut cfg = AuthConfig {
        issuer: "https://example.test".into(),
        authorization_endpoint: "https://example.test/auth".into(),
        token_endpoint: "https://example.test/token".into(),
        client_id: "id".into(),
        scopes: vec![],
        callback_uri: "abc:/x".into(),
        access_secret: "secret".into(),
    };
    let mut done = [0u32; 7];
    for i in 0..1_000_000 {
        let val = r.word();
        let key = r.one(&[
            "x",
            "unknown",
            "code",
            "n",
            "💬",
            "token_type",
            "access_token",
            "expires_in",
            "refresh_token",
            "issuer",
            "subject",
            "subject",
            "unknown",
        ]);
        let extra = r.one(&[
            "null",
            "42",
            "false",
            "[]",
            "-0",
            "1e400",
            "[1,{\"a\":true}]",
            "\"x\"",
            "\"\\ud800\"",
            "{}",
            "-1",
            "1.5",
            "18446744073709551616",
        ]);
        let access = r.one(&[
            "TOK", "-a", "T~_", "=", "a b", "a==b", "abc==", "", "\\u0054", "x/Y", "TOKEN",
        ]);
        let mut token=format!(r#"{{"token_type":"Bearer","access_token":"{access}","subject":"u{val}","issuer":"https://login","{key}":{extra}}}"#).into_bytes();
        r.damage(&mut token);
        let rust = TokenResponse::from_json(&token)
            .ok()
            .map(|t| t.expires_in());
        let k = ffi::oa_token(&token, &mut words, &mut tmp)
            .unwrap()
            .then(|| (words[5] != 0).then_some(words[4]));
        assert_eq!(rust, k, "token {i} {token:?}");
        done[0] += 1;
        let status = [399, 400, 400, 401, 401, 402, 429, 500][r.word() % 8];
        let key = r.one(&["err\\u006fr", "error", "optional", "x", "error_description"]);
        let mut body =
            format!(r#"{{"error":"invalid_grant","{key}":{extra},"n":{val}}}"#).into_bytes();
        r.damage(&mut body);
        let rust = TokenResponse::refusal(status, &body);
        let k = match ffi::oa_refusal(status.into(), &body).unwrap() {
            26 => AuthError::InvalidGrant,
            x => AuthError::TokenHttp((x - 65536) as u16),
        };
        assert_eq!(rust, k, "refusal {i} {body:?}");
        done[1] += 1;
        let scheme = r.one(&[
            "x",
            "APP.Scheme",
            "notes",
            "1test",
            "ftp",
            "about",
            "web+demo",
            "http",
            "abc-",
            "xyz",
            "data",
            "mailto",
            "https",
        ]);
        let path = r.one(&[
            "/",
            "//host/",
            "/a/../b",
            "//localhost:0/x",
            "//[::1]:80/",
            "//user@x/",
            "///",
            "//",
            "//x:65536/",
            "//x:42",
            "/中",
            "/a\t",
            "/\\",
            "/x#",
        ]);
        let query = r.one(&[
            "a",
            "a&b",
            "&a%20b&a+b",
            "%73tate",
            "code",
            "from",
            "iss",
            "error_uri",
            "from&from",
            "%ff&%fe",
            "%EF%BF%BD&%e2%80",
            "%ff",
        ]);
        let s = format!("{scheme}:{path}?{query}={val}");
        let rust = callback_scheme(&s).ok();
        assert_eq!(
            rust.is_some(),
            validate_window(&s, 3, &mut tmp, &mut decoded, &mut mapped),
            "callback window {i} {s}"
        );
        let n = ffi::oa_url(s.as_bytes(), 3, &mut tmp).unwrap() as usize;
        let k = (n != 0).then(|| std::str::from_utf8(&tmp[..n]).unwrap().to_owned());
        assert_eq!(rust, k, "scheme {i} {s}");
        let cap = ffi::oa_validation_room(s.as_bytes(), 3).unwrap() as usize;
        let n = ffi::oa_checked_scheme(s.as_bytes(), 3, &mut tmp[..cap]).unwrap() as usize;
        let k = (n != 0).then(|| std::str::from_utf8(&tmp[..n]).unwrap().to_owned());
        assert_eq!(rust, k, "key-only scheme {i} {s}");
        done[2] += 1;
        let proto = r.one(&["https", "http", "HTTP", "HTTPS", "ws"]);
        let host = r.one(&[
            "127.0.0.1",
            "localhost",
            "LOCALHOST",
            "x.test",
            "a.b:0",
            "127.1",
            "a@test",
            "x:65535",
            "x:65536",
            "[::1]",
            "host:",
            "x%20y",
            "x\\z",
            "127.0.0.2",
            "é.example",
            "127.0.0.999",
            "0x7f000001",
            "bad.123",
            "%ff",
            "xn--",
            "0x1a.012.12",
            "x.y.",
            "a..b",
            "%65xample.test",
        ]);
        let key = r.one(&[
            "code",
            "state",
            "code_challenge",
            "client_id",
            "redirect_uri",
            "%63ode",
            "grant_type",
            "q",
            "q&q",
            "q%20w&q+w",
        ]);
        let s = format!("{proto}://{host}/a{val}?{key}={i}");
        let role = (r.word() % 3) as u32;
        let field = match role {
            0 => &mut cfg.issuer,
            1 => &mut cfg.authorization_endpoint,
            _ => &mut cfg.token_endpoint,
        };
        let old = std::mem::replace(field, s.clone());
        let result = cfg.validate();
        let rust = result.is_ok();
        assert_eq!(
            rust,
            validate_window(&s, role, &mut tmp, &mut decoded, &mut mapped),
            "endpoint window {i} {role} {s}"
        );
        let tag = ffi::oa_config(
            cfg.issuer.as_bytes(),
            cfg.authorization_endpoint.as_bytes(),
            cfg.token_endpoint.as_bytes(),
            cfg.callback_uri.as_bytes(),
            cfg.client_id.as_bytes(),
            cfg.access_secret.as_bytes(),
            &[],
            &mut tmp,
            &mut decoded,
            &mut mapped,
            &mut endpoint,
            &mut sizes,
        )
        .unwrap();
        let k = tag >= 8;
        if let Err(AuthError::InvalidConfig(help)) = result {
            let n = ffi::oa_help(tag, &mut tmp).unwrap() as usize;
            assert_eq!(help.as_bytes(), &tmp[..n], "config help {i} {s}");
        }
        if k && rust {
            let a = sizes[0] as usize;
            let b = sizes[1] as usize;
            let auth = url::Url::parse(&cfg.authorization_endpoint).unwrap();
            let token = url::Url::parse(&cfg.token_endpoint).unwrap();
            assert_eq!(
                auth.as_str().as_bytes(),
                &endpoint[..a],
                "authorize {i} {s}"
            );
            assert_eq!(
                token.as_str().as_bytes(),
                &endpoint[a..a + b],
                "token URL {i} {s}"
            );
        }
        assert_eq!(rust, k, "endpoint {i} {role} {s}");
        match role {
            0 => cfg.issuer = old,
            1 => cfg.authorization_endpoint = old,
            _ => cfg.token_endpoint = old,
        }
        done[3] += 1;
        let deadline = r.one(&[
            "null",
            "0",
            "18446744073",
            "18446744074",
            "-1",
            "{}",
            "[1,2]",
            r#"{"secs":0,"nanos":999999999}"#,
            r#"{"secs":18446744073,"nanos":709551615}"#,
            r#"{"nanos":709551616,"secs":18446744073}"#,
        ]);
        let binding = r.one(&["secret", "abc", ".hidden", "X", "auth.access", "x_"]);
        let mask = r.one(&["", "0", "1", "0,1", "1,0", "2", "0,0"]);
        let raw = if val % 3 == 0 {
            format!(
                r#"{{"v":1,"state":"signed_out","rev":{val},"access_secret":"{binding}","cleanup":[{mask}]}}"#
            )
        } else {
            format!(
                r#"{{"v":1,"slot":{},"rev":{val},"access_secret":"{binding}","issuer":"i","subject":"s","expires_at":{deadline},"turn":{i}}}"#,
                val % 2
            )
        };
        lease.write_credential("auth.session", Some(&raw)).unwrap();
        let rust = committed_revision(&lease).ok();
        let k = ffi::oa_record(raw.as_bytes(), &mut words, &mut tmp)
            .unwrap()
            .then_some(words[1]);
        assert_eq!(rust, k, "record {i} {raw}");
        done[4] += 1;
    }
    done[5] = callbacks(&mut r, cfg.clone());
    done[6] = scopes(&mut r, cfg);
    println!("{done:?}");
}

// Compare the real callback entry through the point of exchange. A fixed
// refusal lets each successful parse finish without installing a login.
fn callbacks(r: &mut Rng, mut cfg: AuthConfig) -> u32 {
    use exact_auth_oauth::{AuthSessionController, TokenTransport};
    use std::cell::RefCell;
    struct Capture<'a>(&'a RefCell<Option<String>>);
    impl TokenTransport for Capture<'_> {
        fn exchange(&self, _: &url::Url, form: &str) -> Result<TokenResponse, AuthError> {
            *self.0.borrow_mut() = url::form_urlencoded::parse(form.as_bytes())
                .find(|(k, _)| k == "code")
                .map(|(_, v)| v.into_owned());
            Err(AuthError::InvalidGrant)
        }
    }
    let store = OAuthMemoryStore::new();
    let observed = RefCell::new(None);
    cfg.callback_uri = "abc:/x?k=a".into();
    let mut live = AuthSessionController::new(cfg.clone(), &store, Capture(&observed)).unwrap();
    let mut d = vec![0; 4096];
    let mut w = vec![0; 4096];
    let mut n = 0;
    for i in 0..1_000_000 {
        let pending = live.begin_sign_in().unwrap();
        let target = r.one(&[
            "abc:/x",
            "ABC:/a/../x",
            "abc:///x",
            "abc:/x",
            "xyz:/x",
            "abc:/x",
            "abc://host/x",
            "abc:/x",
            "abc:/z",
        ]);
        let code = r.one(&[
            "",
            "abc",
            "abc+123",
            "%ff",
            "%fe",
            "x%00z",
            "%e2%80",
            "%2B",
            "%25",
            "%26",
            "x&code=y",
            "%E2%9D%A4",
        ]);
        let extra = r.one(&[
            "",
            "&iss=https://example.test",
            "&iss=other",
            "&k=a",
            "&error=access_denied",
            "&error=other",
            "&%73tate=z",
            "&a&b",
            "&z=1",
            "&a+a&a%20a",
            "#",
        ]);
        let k = r.one(&["k=a", "k=a", "k=b", "k=%61", "x=a"]);
        let correct = r.word() % 3 != 0;
        let state = if correct {
            pending.state.as_str()
        } else {
            "different"
        };
        let raw = format!("{target}?{k}&state={state}&code={code}{extra}");
        let rust = live
            .complete_callback(pending.nonce_generation, &raw)
            .unwrap_err();
        let mut m = [0; 135];
        m[1] = 73;
        m[9] = 1;
        m[14] = 5;
        for (slot, s) in [
            (108, &cfg.issuer),
            (112, &cfg.callback_uri),
            (115, &pending.state),
            (122, &raw),
        ] {
            assert!(ffi::oa_save(&mut m, &mut d, slot, s.as_bytes()).unwrap());
        }
        let op = ffi::oa_step(&mut m, &mut d, &mut w).unwrap();
        assert!(matches!(op, 1 | 16));
        m[3] = u64::from(op == 16);
        let op = ffi::oa_step(&mut m, &mut d, &mut w).unwrap();
        let expected = match (op, m[2]) {
            (2, 0) => AuthError::InvalidGrant,
            (0, 15) => AuthError::InvalidCallback,
            (0, 16) => AuthError::StateMismatch,
            (0, 17) => AuthError::IssuerMismatch,
            (0, 18) => AuthError::AccessDenied,
            (0, 19) => AuthError::AuthorizationRefused,
            pair => panic!("unexpected callback {i} {pair:?} {raw:?}"),
        };
        assert_eq!(rust, expected, "callback {i} {raw:?}");
        let received = observed.take();
        let k = (op == 2).then(|| {
            let pos = m[117] as u32 as usize - 1;
            &d[pos..pos + (m[117] >> 32) as usize]
        });
        assert_eq!(
            received.as_deref().map(str::as_bytes),
            k,
            "code {i} {raw:?}"
        );
        n += 1;
    }
    n
}

// Compare the emitted form suffix with the public Rust controller. The
// varying state and challenge precede this field and need no substitution.
fn scopes(r: &mut Rng, mut cfg: AuthConfig) -> u32 {
    use exact_auth_oauth::{AuthSessionController, TokenTransport};
    struct Unused;
    impl TokenTransport for Unused {
        fn exchange(&self, _: &url::Url, _: &str) -> Result<TokenResponse, AuthError> {
            unreachable!()
        }
    }
    let store = OAuthMemoryStore::new();
    let mut compared = 0;
    let mut dst = [0; 1024];
    for i in 0..1_000_000 {
        cfg.scopes.clear();
        for _ in 0..(r.word() % 5) {
            let a = r.one(&["", "user", "A", "日", "%", "x+y", "💬", "é"]);
            let b = r.one(&[
                "", " ", "\u{a0}", "\u{7f}", "\0", "\n", ":", "~", "*", "&", "+", "=", "?", "/",
                "-", ".",
            ]);
            cfg.scopes.push(format!("{a}{b}{}", r.word()));
        }
        if i % 31 == 0 {
            cfg.scopes.push(String::new());
        }
        let rust = AuthSessionController::new(cfg.clone(), &store, Unused);
        let valid = cfg
            .scopes
            .iter()
            .all(|s| ffi::oa_piece(s.as_bytes(), 6, 1).unwrap() == 2);
        assert_eq!(valid, rust.is_ok(), "scope validation {i} {:?}", cfg.scopes);
        match rust {
            Ok(mut live) => {
                let url = live.begin_sign_in().unwrap().authorize_url;
                let expected = &url[url.find("&scope=").unwrap_or(url.len())..];
                let mut stream = ffi::OaScopeStream::default();
                for value in &cfg.scopes {
                    for (j, part) in value.as_bytes().chunks(1 + r.word() % 9).enumerate() {
                        let start = stream.written as usize;
                        let size = ffi::oa_scope_room(part.len() as u64).unwrap() as usize;
                        assert!(ffi::oa_scope_part(
                            part,
                            j == 0,
                            &mut stream,
                            &mut dst[start..start + size]
                        )
                        .unwrap());
                    }
                }
                assert_eq!(
                    expected.as_bytes(),
                    &dst[..stream.written as usize],
                    "scope bytes {i} {:?}",
                    cfg.scopes
                );
            }
            Err(AuthError::InvalidConfig(help)) => {
                let n = ffi::oa_help(6, &mut dst).unwrap() as usize;
                assert_eq!(
                    help.as_bytes(),
                    &dst[..n],
                    "scope error {i} {:?}",
                    cfg.scopes
                );
            }
            Err(e) => panic!("scope {i} {:?} {e:?}", cfg.scopes),
        }
        compared += 1;
    }
    compared
}
