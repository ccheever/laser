use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use exact_auth_test_idp::IdpConfig;
use sha2::{Digest, Sha256};
fn main() {
    traces();
    let _config = IdpConfig::default();
    let test = include_str!("../tests/protocol.rs");
    let verifier = test
        .split("const VERIFIER: &str = \"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    let mut seed = 39u32;
    for (i, n) in [0, 42, 43, 55, 56, 64, 128, 129, verifier.len()]
        .into_iter()
        .enumerate()
    {
        let mut v: String = (0..n)
            .map(|_| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                (b'a' + (seed % 26) as u8) as char
            })
            .collect();
        if n == verifier.len() {
            v = verifier.to_string()
        }
        let expected = URL_SAFE_NO_PAD.encode(Sha256::digest(&v));
        println!("pub fn test_id_challenge_{i}() -> bool:\n\tvar dst: FixedArray[u8, 43]=fixed_new()\n\tif not id_challenge(verifier: b\"{v}\", edit dst: dst.as_mut_slice()): return false\n\treturn dst.as_slice().eq_at(0, b\"{expected}\")");
    }
}

use exact_auth_test_idp::{FaultConfig, Served};
#[path = "../src/protocol.rs"]
mod protocol;
#[path = "../src/wire.rs"]
mod wire;
use serde_json::Value;
use std::collections::BTreeMap;
use std::time::Duration;
use url::{form_urlencoded, Url};

fn lit(b: &[u8]) -> String {
    format!(
        "b\"{}\"",
        b.iter().map(|x| format!("\\x{x:02x}")).collect::<String>()
    )
}
const ISSUER: &str = "http://127.0.0.1:31415";
struct Trace {
    owner: protocol::Provider,
    names: BTreeMap<String, String>,
    id: u8,
    flags: u32,
}
impl Trace {
    fn new(index: usize, config: IdpConfig, flags: u32) -> Self {
        let ttl = config
            .code_ttl
            .unwrap_or(Duration::from_secs(60))
            .as_nanos();
        let access = config
            .access_ttl
            .unwrap_or(Duration::from_secs(3600))
            .as_secs();
        let mut cfg = vec![];
        let mut add = |tag: u8, v: &str| {
            cfg.push(tag);
            cfg.extend((v.len() as u32).to_le_bytes());
            cfg.extend(v.as_bytes())
        };
        add(1, ISSUER);
        if let Some(x) = &config.default_account {
            add(2, x)
        }
        for x in &config.accounts {
            add(3, x)
        }
        for x in &config.allowed_callback_schemes {
            add(4, x)
        }
        let owner = protocol::Provider::new(config, ISSUER.into()).unwrap();
        println!("pub fn test_id_trace_{index}() -> bool:\n\tvar m: FixedArray[u64, 20]=fixed_new()\n\tvar d: FixedArray[u8, 32768]=fixed_new()\n\tvar saved: FixedArray[u8, 4096]=fixed_new()\n\tvar outbuf: FixedArray[u8, 32768]=fixed_new()\n\tlet cfg={}\n\tif not id_config(edit m: m.as_mut_slice(), cfg:, ttl: {ttl}, access: {access}, defaults: 0): return false",lit(&cfg));
        Self {
            owner,
            names: BTreeMap::new(),
            id: 0,
            flags,
        }
    }
    fn normalize(&self, s: &str) -> String {
        let mut text = s.to_string();
        for (old, new) in &self.names {
            text = text.replace(old, new)
        }
        text
    }
    fn step(
        &mut self,
        method: &str,
        target: &str,
        form: Option<&str>,
        bearer: &str,
    ) -> (u16, String) {
        self.id += 1;
        let f = self.flags;
        let fault = FaultConfig {
            wrong_state: f & 1 != 0,
            wrong_iss: f & 2 != 0,
            access_denied: f & 4 != 0,
            http_500_token: f & 8 != 0,
            malformed_token_json: f & 16 != 0,
            expired_token: f & 32 != 0,
            token_in_subject: f & 64 != 0,
            reject_bearer: f & 128 != 0,
            ..Default::default()
        };
        let response = self.owner.respond(
            wire::Request {
                method: method.into(),
                target: target.into(),
                form: form.map(|v| v.as_bytes().to_vec()),
                bearer: Some(bearer.into()),
            },
            fault,
        );
        let status = response.code();
        let mut entropy = [self.id; 64];
        entropy[32..].fill(self.id + 100);
        let (kind, text) = match response {
            wire::Response::Redirect(s) => {
                if let Some((_, code)) = Url::parse(&s)
                    .unwrap()
                    .query_pairs()
                    .find(|(k, _)| k == "code")
                {
                    self.names
                        .insert(code.into_owned(), URL_SAFE_NO_PAD.encode(&entropy[..32]));
                }
                (2, s)
            }
            wire::Response::Content(_, ty, s) => {
                if let Ok(v) = serde_json::from_str::<Value>(&s) {
                    if let Some(access) = v["access_token"].as_str() {
                        self.names
                            .insert(access.to_owned(), URL_SAFE_NO_PAD.encode(&entropy[..32]));
                        self.names.insert(
                            v["refresh_token"].as_str().unwrap().to_owned(),
                            URL_SAFE_NO_PAD.encode(&entropy[32..]),
                        );
                    }
                }
                (u32::from(ty.starts_with("text/html")), s)
            }
        };
        let expected = self.normalize(&text);
        let flags = f + if form.is_some() { 256 } else { 0 };
        println!("\tif id_respond(edit m: m.as_mut_slice(), edit d: d.as_mut_slice(), edit outbuf: outbuf.as_mut_slice(), edit saved: saved.as_mut_slice(), cfg:, method: b\"{method}\", target: {}, bearer: {}, form: {}, random: {}, status: b\"\", body: b\"\", flags: {flags}, now: {})!={}: return false",lit(target.as_bytes()),lit(self.normalize(bearer).as_bytes()),lit(self.normalize(form.unwrap_or_default()).as_bytes()),lit(&entropy),self.id,expected.len());
        println!("\tif m[15]!={status} or m[16]!={kind} or m[2]!={} or m[18]!={} or not outbuf.as_slice().eq_at(0, {}): return false",self.owner.refreshes(),self.owner.served().len(),lit(expected.as_bytes()));
        (status, text)
    }
    fn get(&mut self, path: &str) -> String {
        self.step("GET", path, None, "").1
    }
    fn post(&mut self, fields: &[(&str, &str)]) -> String {
        let body = form_urlencoded::Serializer::new(String::new())
            .extend_pairs(fields)
            .finish();
        self.step("POST", "/oauth/token", Some(&body), "").1
    }
    fn authorize(&mut self, uri: &str, account: Option<&str>) -> String {
        self.get(&auth(uri, account, None))
    }
    fn code(&mut self, uri: &str, account: Option<&str>) -> String {
        let redir = self.authorize(uri, account);
        let url = Url::parse(&redir).unwrap();
        url.query_pairs()
            .find(|(k, _)| k == "code")
            .unwrap()
            .1
            .into_owned()
    }
    fn redeem(&mut self, code: &str, client: &str, uri: &str, verifier: &str) -> String {
        self.post(&[
            ("grant_type", "authorization_code"),
            ("code", code),
            ("client_id", client),
            ("redirect_uri", uri),
            ("code_verifier", verifier),
        ])
    }
    fn rotate(&mut self, token: &str) -> String {
        self.post(&[
            ("grant_type", "refresh_token"),
            ("client_id", CLIENT),
            ("refresh_token", token),
        ])
    }
    fn end(&mut self) {
        self.get("/fixture/log");
        println!("\treturn true");
    }
}
include!(concat!(env!("K_WORK"), "/inputs.rs"));
fn auth(uri: &str, account: Option<&str>, change: Option<(&str, Option<&str>)>) -> String {
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(VERIFIER));
    let mut q = form_urlencoded::Serializer::new(String::new());
    for (k, v) in [
        ("response_type", "code"),
        ("client_id", CLIENT),
        ("redirect_uri", uri),
        ("state", "state & value"),
        ("code_challenge", &challenge),
        ("code_challenge_method", "S256"),
    ] {
        if let Some((field, replacement)) = change {
            if k == field {
                if let Some(value) = replacement {
                    q.append_pair(k, value);
                }
                continue;
            }
        }
        q.append_pair(k, v);
    }
    if let Some(account) = account {
        q.append_pair("account", account);
    }
    format!("/oauth/authorize?{}", q.finish())
}
fn value(s: &str, k: &str) -> String {
    serde_json::from_str::<Value>(s).unwrap()[k]
        .as_str()
        .unwrap()
        .to_owned()
}
fn traces() {
    let mut t = Trace::new(0, Default::default(), 0);
    t.authorize(CALLBACK, None);
    for name in ["alice", "bob"] {
        let code = t.code(CALLBACK, Some(name));
        t.redeem(&code, CLIENT, CALLBACK, VERIFIER);
    }
    t.authorize(CALLBACK, Some("deny"));
    t.end();
    let mut t = Trace::new(1, Default::default(), 0);
    for (client, uri, verifier) in [
        ("other", CALLBACK, VERIFIER),
        (CLIENT, "notes://login/other", VERIFIER),
        (
            CLIENT,
            CALLBACK,
            "incorrect_verifier_with_at_least_43_characters",
        ),
    ] {
        let c = t.code(CALLBACK, Some("alice"));
        t.redeem(&c, client, uri, verifier);
        t.redeem(&c, CLIENT, CALLBACK, VERIFIER);
    }
    let c = t.code(CALLBACK, Some("alice"));
    let body = t.redeem(&c, CLIENT, CALLBACK, VERIFIER);
    t.redeem(&c, CLIENT, CALLBACK, VERIFIER);
    let refresh = value(&body, "refresh_token");
    t.rotate(&refresh);
    t.rotate(&refresh);
    t.get("/api/me");
    t.step("GET", "/api/me", None, &value(&body, "access_token"));
    t.end();
    let mut t = Trace::new(2, Default::default(), 0);
    for key in [
        "response_type",
        "client_id",
        "redirect_uri",
        "state",
        "code_challenge",
        "code_challenge_method",
    ] {
        t.get(&auth(CALLBACK, None, Some((key, None))));
    }
    t.get(&auth(
        CALLBACK,
        None,
        Some(("code_challenge_method", Some("plain"))),
    ));
    for (at, ch) in [(0, "!"), (42, "B")] {
        let mut bad = URL_SAFE_NO_PAD.encode(Sha256::digest(VERIFIER));
        bad.replace_range(at..=at, ch);
        for account in [None, Some("alice")] {
            t.get(&auth(
                CALLBACK,
                account,
                Some(("code_challenge", Some(&bad))),
            ));
        }
    }
    t.end();
    for (i, group) in EXTERNAL.chunks(6).enumerate() {
        let mut t = Trace::new(3 + i, Default::default(), 0);
        for uri in group {
            for a in [None, Some("alice")] {
                t.authorize(uri, a);
            }
        }
        t.end();
    }
    let mut t = Trace::new(
        5,
        IdpConfig {
            allowed_callback_schemes: [
                "com.example.notes",
                "mailto",
                "tel",
                "sms",
                "about",
                "blob",
            ]
            .map(String::from)
            .to_vec(),
            ..Default::default()
        },
        0,
    );
    for &(uri, expected) in CUSTOM {
        if expected == 302 {
            let c = t.code(uri, Some("alice"));
            t.redeem(&c, CLIENT, uri, VERIFIER);
        } else {
            t.authorize(uri, Some("alice"));
        }
    }
    t.end();
    let mut t = Trace::new(6, Default::default(), 0);
    for uri in LOOPBACK {
        let c = t.code(uri, Some("alice"));
        t.redeem(&c, CLIENT, uri, VERIFIER);
    }
    t.end();
    for (i, f) in [32, 64, 0, 3, 4, 8, 16].into_iter().enumerate() {
        let mut config = IdpConfig::default();
        if f == 32 {
            config.default_account = Some("fixture".into());
            config.accounts = vec!["alice".into(), "bob".into(), "fixture".into()]
        }
        if f == 0 {
            config.code_ttl = Some(Duration::ZERO)
        }
        let mut t = Trace::new(7 + i, config, f);
        if f == 4 {
            t.authorize(CALLBACK, Some("alice"));
        } else {
            let c = t.code(CALLBACK, if f == 32 { None } else { Some("alice") });
            let body = t.redeem(&c, CLIENT, CALLBACK, VERIFIER);
            if f == 32 {
                t.step("GET", "/api/me", None, &value(&body, "access_token"));
            }
        }
        t.end();
    }
    let mut t = Trace::new(
        14,
        IdpConfig {
            access_ttl: Some(Duration::from_secs(120)),
            ..Default::default()
        },
        0,
    );
    let c = t.code(CALLBACK, Some("alice"));
    let body = t.redeem(&c, CLIENT, CALLBACK, VERIFIER);
    let r = value(&body, "refresh_token");
    let rotated = t.rotate(&r);
    t.rotate(&r);
    let a = value(&rotated, "access_token");
    t.step("GET", "/api/me", None, &a);
    t.flags = 128;
    t.step("GET", "/api/me", None, &a);
    t.flags = 0;
    t.owner.expire_access();
    println!(
        "\tlet expired=id_control(edit m: m.as_mut_slice(), edit d: d.as_mut_slice(), event: 1)"
    );
    t.step("GET", "/api/me", None, &a);
    t.step("GET", "/api/me", None, &value(&body, "access_token"));
    t.owner.revoke_refresh();
    println!(
        "\tlet revoked=id_control(edit m: m.as_mut_slice(), edit d: d.as_mut_slice(), event: 2)"
    );
    t.rotate(&value(&rotated, "refresh_token"));
    t.end();
    let mut t = Trace::new(15, Default::default(), 0);
    for uri in [
        "notes://x/c?state=f",
        "notes://x/c?%63ode=f",
        "notes://x/c#x",
        "notes://user@x/",
        "http://localhost:65536/x",
    ] {
        t.authorize(uri, None);
    }
    t.get("/missing");
    t.get("/oauth/authorize?a=1&a=2");
    t.step("POST", "/oauth/token", None, "");
    t.post(&[("grant_type", "other")]);
    t.end();
}
