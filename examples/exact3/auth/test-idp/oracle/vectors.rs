use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use exact_auth_test_idp::IdpConfig;
use sha2::{Digest, Sha256};
fn main() {
    wire_cases();
    cli_cases();
    traces();
    survivors();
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
        // Large traces lend heap workspaces sized for id_space.
        let buffers = if (LARGE..LARGE + 2).contains(&index) {
            "\tvar d: Arena[u8]=arena_new(0)\n\tvar outbuf: Arena[u8]=arena_new(0)\n\tvar saved: Arena[u8]=arena_new(0)\n\tfor i in 0..<2000000:\n\t\tif not d.push(0) or not outbuf.push(0): return false\n\tfor i in 0..<262144:\n\t\tif not saved.push(0): return false".to_string()
        } else {
            "\tvar d: FixedArray[u8, 32768]=fixed_new()\n\tvar outbuf: FixedArray[u8, 32768]=fixed_new()\n\tvar saved: FixedArray[u8, 4096]=fixed_new()".to_string()
        };
        println!("pub fn test_id_trace_{index}() -> bool:\n\tvar m: FixedArray[u64, 20]=fixed_new()\n{buffers}\n\tlet cfg={}\n\tif not id_config(edit m: m.as_mut_slice(), cfg:, ttl: {ttl}, access: {access}, defaults: 0): return false",lit(&cfg));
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
            token_status: (f & 512 != 0).then_some(if f & 2048 != 0 {
                "302 Found"
            } else {
                "429 Slow"
            }),
            token_body: (f & 1024 != 0).then_some("chosen"),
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
                (
                    if status == 429 {
                        3
                    } else {
                        u32::from(ty.starts_with("text/html"))
                    },
                    s,
                )
            }
        };
        let expected = self.normalize(&text);
        let flags = (f & 2047) + if form.is_some() { 256 } else { 0 };
        println!("\tif id_respond(edit m: m.as_mut_slice(), edit d: d.as_mut_slice(), edit outbuf: outbuf.as_mut_slice(), edit saved: saved.as_mut_slice(), cfg:, method: b\"{method}\", target: {}, bearer: {}, form: {}, random: {}, status: {}, body: {}, flags: {flags}, now: {})!={}: return false",lit(target.as_bytes()),lit(self.normalize(bearer).as_bytes()),lit(self.normalize(form.unwrap_or_default()).as_bytes()),lit(&entropy),lit(fault.token_status.unwrap_or("").as_bytes()),lit(fault.token_body.unwrap_or("").as_bytes()),self.id,expected.len());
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
        let mut journal = Vec::new();
        for served in self.owner.served() {
            journal.extend(u64::from(served.status).to_le_bytes());
            for field in [&served.method, &served.path] {
                journal.extend(u32::try_from(field.len()).unwrap().to_le_bytes());
                journal.extend(field.as_bytes());
            }
        }
        println!("\tif id_snapshot(m: m.as_slice(), d: d.as_slice(), kind: 4, edit dst: outbuf.as_mut_slice())!={}: return false",journal.len());
        println!("\treturn outbuf.as_slice().eq_at(0,{})", lit(&journal));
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
    for (i, uris) in [
        "notes://host/a/b/../c",
        "notes:/a/../",
        "notes:a/../b",
        "notes://",
        "notes://@x/",
        "notes://:@x/",
        "notes:///./abc",
        "notes://[::ffff:1.2.3.4]/",
        "notes://λ/🚀",
        "notes://x:/",
        "notes:/a/..//b",
        "notes:/..",
        "notes://host",
        "notes://host?",
        "notes://host?from=f&",
        "notes:foo bar",
        "notes:foo bar?x=1",
        "notes:/a^b",
        "notes:/a|b",
        "notes://x/a%20b",
        "notes://x:0",
        "notes://x:0000",
        "notes:/  x/",
        "notes://:123/x",
        "notes://[]/",
        "notes://x[::]/",
        "notes:",
        "notes:?",
        "http://LOCALHOST:80",
        "http://localhost?q=1",
        "http://localhost/../a?x='",
        "notes:/a/%2E%2e/q",
        "notes://[::1::]/",
        "notes://[1:0:0:4:5:0:0:8]/",
        "notes:/abc ",
        "notes:/z/./t?from=xx",
    ]
    .chunks(8)
    .enumerate()
    {
        let mut t = Trace::new(16 + i, Default::default(), 0);
        for uri in uris {
            t.authorize(uri, Some("alice"));
        }
        t.end();
    }
    let mut t = Trace::new(21, Default::default(), 0);
    t.authorize(CALLBACK, Some("unknown"));
    t.authorize(CALLBACK, Some(""));
    t.flags = 4;
    t.authorize(CALLBACK, Some("unknown"));
    t.authorize("notes:/x?error=a", Some("alice"));
    t.flags = 0;
    let code = t.code(CALLBACK, Some("alice"));
    t.flags = 512 | 1024 | 8 | 16;
    t.step("POST", "/oauth/token", None, "");
    t.step("POST", "/oauth/token", Some("x=a&x=b"), "");
    t.redeem(&code, CLIENT, CALLBACK, VERIFIER);
    t.flags = 512;
    t.post(&[("grant_type", "bad")]);
    t.flags = 512 | 1024 | 2048;
    t.redeem(&code, CLIENT, CALLBACK, VERIFIER);
    t.flags = 0;
    let token = t.redeem(&code, CLIENT, CALLBACK, VERIFIER);
    let refresh = value(&token, "refresh_token");
    t.flags = 8 | 16;
    t.rotate(&refresh);
    t.flags = 16;
    t.rotate(&refresh);
    t.flags = 0;
    t.post(&[
        ("grant_type", "refresh_token"),
        ("client_id", "mismatch"),
        ("refresh_token", &refresh),
    ]);
    t.post(&[("grant_type", "refresh_token"), ("refresh_token", &refresh)]);
    t.end();
    let mut t = Trace::new(22, Default::default(), 0);
    for uri in [
        "notes://[1:2:3:4:5:6:7:8]/",
        "notes://[::]/",
        "notes://[1:2:3:4:5:6:7:8:9]/",
        "notes://[abcd:0:0:0:f:ff:ff:0]/",
        "notes://[::ffff:192.0.2.255]/",
        "notes://[::ffff:192.0.2.256]/",
        "notes://[::ffff:192.0.2.01]/",
        "notes://[::ffff:192.0.2]/",
        "notes://[::ffff:192.0.2.a]/",
        "notes://[:::]/",
        "notes://host:65535",
        "notes://host:99999",
        "notes:/./a/..",
        "notes:/b/..//x",
        "NOTES:one?x=1&iss=y",
        "notes:/a?error=y",
        "notes:/a?is%73=",
    ] {
        t.authorize(uri, Some("bob"));
    }
    t.end();
    let mut t = Trace::new(23, Default::default(), 0);
    t.authorize("http://127.0.0.1./cb", Some("alice"));
    t.authorize("notes://lo gin/cb", Some("alice"));
    t.authorize("notes:/cb?x", Some("alice"));
    t.end();
    for (i, uri) in [
        "http://127.0.0.1/C:/..", "http://127.0.0.1/C|/..",
        "http://127.0.0.1/C:/a/../..", "notes://:@/cb", "notes://@/cb",
        "notes://:@", "notes://@","notes://:@?q","notes://h/a/C:/..",
        "notes:/C:/..","notes://h/C:/../cb","notes://h/2:/..",
    ].into_iter().enumerate() {
        let mut t=Trace::new(46+i, Default::default(),0);
        t.authorize(uri,Some("alice"));
        t.end();
    }
    for (i,host) in ["127.0.0.1", "127.0.0.1.", "127.0.0.1%2e", "127.0.0.1。", "127.0.0.1．", "127.0.0.1｡", "127.0.0.1..", "127.0.0.10", "127.0.0.1%00", "127.1", "localhost", "LOCALHOST", "localhost.", "localhost%2e", "[::1]", "[0:0::1]", "[::1].", "127.0.0.1%EF%BC%8E", "127.0.0.1%EF%BB%BF"].into_iter().enumerate() {
        let mut t=Trace::new(24+i, Default::default(),0);
        for suffix in ["/cb", ":80/cb?x", ":31415", ":65535/a/../b", ":65536/", "/cb?state=bad"] {
            t.authorize(&format!("http://{host}{suffix}"),Some("alice"));
        }
        t.end();
    }
    for (i,seconds) in [18446744073,18446744074,1<<62].into_iter().enumerate(){
        let mut t=Trace::new(43+i,IdpConfig {access_ttl:Some(Duration::from_secs(seconds)),..Default::default()},0);
        let c=t.code(CALLBACK,Some("alice"));
        t.redeem(&c,CLIENT,CALLBACK,VERIFIER);
        t.end();
    }
    // Direct calls above the 16384-byte wire limit (audit A5): Rust answers.
    for (i,uri) in [format!("http://127.0.0.1/{}","a".repeat(16250)),format!("notes:/{}","%41".repeat(6000))].iter().enumerate() {
        let mut t=Trace::new(LARGE+i,Default::default(),0);
        t.authorize(uri,Some("alice"));
        t.authorize(uri,None);
        t.end();
    }
}
const LARGE: usize = 58;
// Inputs behind the K replay's private mutation tests, checked here by Rust.
fn survivors() {
    for (i, uri) in ["notes://[:11:2]/", "notes://[::11:2]/", "notes://[1::2]/", "notes:/cb?a'b",
        "http://127.0.0.1%fz/", "http://127.0.0.1%2z/"].into_iter().enumerate() {
        let mut t=Trace::new(60+i, Default::default(),0);
        t.authorize(uri,Some("alice"));
        t.end();
    }
    // Empty pairs are skipped by form_urlencoded, alone or in a run.
    let mut t=Trace::new(66, Default::default(),0);
    let target=auth(CALLBACK,Some("alice"),None);
    t.get(&target.replacen('?',"?&",1).replacen('&',"&&&",2));
    t.get(&format!("{target}&"));
    t.end();    // Scheme characters, userinfo on a native scheme and a bad first hex digit.
    let mut t=Trace::new(68, Default::default(),0);
    for uri in ["http://127.0.0.1%z1/", "http://127.0.0.%z1/", "no_tes:/cb", "n!x:/cb", "notes://u@h/cb",
        "notes://:p@h/cb", "notes://u:@h/cb", "notes://:@h/cb"] {
        t.authorize(uri,Some("alice"));
    }
    t.end();
    let native=IdpConfig { allowed_callback_schemes: vec!["no_tes".into(), "a-b.c+d".into()], ..Default::default() };
    let mut t=Trace::new(69, native,0);
    for uri in ["no_tes:/cb", "a-b.c+d:/cb", "A-B.C+D:/cb"] {
        t.authorize(uri,Some("alice"));
    }
    t.end();
    // Only POST /oauth/token reaches the token grant.
    let mut t=Trace::new(67, Default::default(),0);
    t.step("POST","/other",Some("grant_type=refresh_token"),"");
    t.step("GET","/oauth/token",None,"");
    t.step("PUT","/oauth/token",Some("grant_type=refresh_token"),"");
    t.end();
}

fn streams() -> (std::net::TcpStream, std::net::TcpStream) {
    let socket = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let a = std::net::TcpStream::connect(socket.local_addr().unwrap()).unwrap();
    (a, socket.accept().unwrap().0)
}
fn wire_cases() {
    use std::io::{Read, Write};
    let mut requests=vec![
        "GET /fixture/log HTTP/1.1\r\nHost: x\r\n\r\n".to_string(),
        "GET /api/me HTTP/1.0\r\nAuthorization: Bearer abc\r\n\r\n".into(),
        "POST /oauth/token?a HTTP/1.1\r\nContent-Type: Application/X-Www-form-urlencoded ; charset=utf-8\r\nCONTENT-Length: 3\r\n\r\nx=2".into(),
        "GET / HTTP/1.1\r\nContent-Length: 0\r\nContent-Length: 0\r\n\r\n".into(),
        "POST / HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n".into(),
        "GET / HTTP/1.1\n\n".into(),
        "POST / HTTP/1.1\r\nContent-Length: 16385\r\n\r\n".into(),
        "POST / HTTP/1.1\r\nContent-Length: 3\r\n\r\nxy".into(),
        "GET / HTTP/1.2\r\n\r\n".into(),
        "GET / HTTP/1.1\r\nInvalid Name: x\r\n\r\n".into(),
    ];
    for req in [
        "\r\nPOST /x HTTP/1.0\r\nContent-Length: \u{a0}+3\u{3000}\r\nContent-Type: \u{a0}application/x-www-form-urlencoded\u{a0}; x\r\nAuthorization:\tBearer abc\t\r\nAuthorization: Bearer abcdef\r\n\r\nk=v",
        "POST / HTTP/1.1\r\nContent-Length: -1\r\n\r\n",
        "GET / HTTP/1.1\r\nX: a\x7f\r\n\r\n",
        "GET / HTTP/1.1\r\n:X\r\n\r\n",
        "GET / HTTP/1.1\r\nX: a\rz\r\n\r\n",
        "GET / HTTP/1.1\r\nAuthorization: Basic xy\r\nAuthorization: Bearer abc\r\n\r\n",
        "GET / HTTP/1.1\r\nContent-Type: text/plain\r\nContent-Type: application/x-www-form-urlencoded\r\n\r\n",
        "GET / HTTP/1.1\r\nContent-Length: 1\r\nTransfer-Encoding: chunked\r\n\r\nx",
        "GET /\x7f HTTP/1.1\r\n\r\n","GET  HTTP/1.1\r\n\r\n","G@T / HTTP/1.1\r\n\r\n",
        "GET / HTTP/1.1z\r\n\r\n","GET / HTTP/1.1\r\nHost: x\r\n\r\n",
        "\nGET / HTTP/1.1\r\n\r\n","\n\r\nGET / HTTP/1.1\r\n\r\n"
    ] { requests.push(req.into()); }
    for count in [32, 33] {
        requests.push(format!(
            "GET / HTTP/1.1\r\n{}\r\n",
            "X: 0\r\n".repeat(count)
        ))
    }
    for (i, text) in requests.iter().enumerate() {
        let (mut a, b) = streams();
        a.write_all(text.as_bytes()).unwrap();
        a.shutdown(std::net::Shutdown::Write).unwrap();
        let reply = wire::read(&b).unwrap();
        println!("pub fn test_id_read_{i}() -> bool:\n\tvar ix: FixedArray[u32, 10]=fixed_new()\n\tlet s={}\n\tif id_read(s: s.take(3), edit spans: ix.as_mut_slice(), eof: false, timeouts: true)<=0: return false\n\tlet r=id_read(s:, edit spans: ix.as_mut_slice(), eof: true, timeouts: true)",lit(text.as_bytes()));
        if let Some(req) = reply {
            println!(
                "\tif r!=0 or ix[8]!={}: return false",
                u32::from(req.form.is_some()) * 256
            );
            for (index, data) in [
                (0, Some(req.method.into_bytes())),
                (2, Some(req.target.into_bytes())),
                (4, req.bearer.map(String::into_bytes)),
                (6, req.form),
            ] {
                if let Some(data) = data {
                    println!(
                        "\tif ix[{}]-ix[{index}]!={} or not s.eq_at(ix[{index}],{}): return false",
                        index + 1,
                        data.len(),
                        lit(&data)
                    );
                } else if index == 4 {
                    println!("\tif ix[4]!=ix[5]: return false")
                }
            }
            println!("\treturn true")
        } else {
            println!("\treturn r== -1")
        }
    }
    for (i, reply) in [
        wire::bad_request(),
        wire::Response::Redirect("notes://login/callback".into()),
        wire::Response::Content("200 OK", "text/html; charset=utf-8", "λ".into()),
        wire::Response::Content("408 Request Timeout", "application/json", "{}".into()),
    ]
    .into_iter()
    .enumerate()
    {
        let (mut a, b) = streams();
        let call=match &reply{
            _ if i==0=>"id_bad(edit dst: dst.as_mut_slice())".into(),
            wire::Response::Redirect(v)=>format!("id_write(code: 302, kind: 2, custom: b\"\", payload: {}, edit dst: dst.as_mut_slice())",lit(v.as_bytes())),
            wire::Response::Content(line,_,s)=>format!("id_write(code: {}, kind: {}, custom: {}, payload: {}, edit dst: dst.as_mut_slice())",reply.code(),if i==2{1}else{3},lit(line.as_bytes()),lit(s.as_bytes())),
        };
        wire::write(b, reply);
        let mut bytes = vec![];
        a.read_to_end(&mut bytes).unwrap();
        println!("pub fn test_id_write_{i}() -> bool:\n\tvar dst: FixedArray[u8, 1024]=fixed_new()\n\tlet n={call}\n\treturn n=={} and dst.as_slice().eq_at(0,{})",bytes.len(),lit(&bytes));
    }
}
fn cli_cases() {
    let bin = std::path::PathBuf::from(std::env::var_os("CARGO_TARGET_DIR").unwrap())
        .join("debug/exact-auth-idp");
    for (i, args) in [
        vec!["--port"],
        vec!["--account"],
        vec!["--port", "-1"],
        vec!["--port", "65536"],
        vec!["--port", "abc"],
        vec!["--what"],
        vec!["--port", "+80", "--bad"],
    ]
    .iter()
    .enumerate()
    {
        let output = std::process::Command::new(&bin)
            .args(args)
            .output()
            .unwrap();
        assert!(!output.status.success());
        let err = String::from_utf8(output.stderr).unwrap();
        let reason = err.split('"').nth(1).unwrap();
        println!("pub fn test_id_cli_{i}() -> bool:\n\tvar state: FixedArray[u32, 3]=fixed_new()\n\tvar d: FixedArray[u8, 128]=fixed_new()\n\tvar r: u32=0");
        for arg in args {
            println!(
                "\tr=id_arg(edit state: state.as_mut_slice(), arg: {}, done: false)",
                lit(arg.as_bytes())
            );
        }
        println!("\tif r==0: r=id_arg(edit state: state.as_mut_slice(), arg: b\"\", done: true)\n\tlet n=id_diagnostic(reason: r, pending: state[0], arg: {}, edit dst: d.as_mut_slice())\n\treturn r>=3 and n=={} and d.as_slice().eq_at(0,{})",lit(args.last().unwrap().as_bytes()),reason.len(),lit(reason.as_bytes()));
    }
    let src = include_str!("../src/bin/exact-auth-idp.rs");
    let config = include_str!("../src/lib.rs")
        .split("pub struct FaultConfig {")
        .nth(1)
        .unwrap();
    let fields: Vec<_> = config
        .lines()
        .take_while(|s| *s != "}")
        .filter(|s| s.contains(": bool,"))
        .map(|s| {
            s.trim()
                .strip_prefix("pub ")
                .unwrap()
                .split(':')
                .next()
                .unwrap()
        })
        .collect();
    println!("pub fn test_id_cli_options() -> bool:\n\tvar state: FixedArray[u32, 3]=fixed_new()");
    for line in src.lines().filter(|s| s.contains("config.faults.")) {
        let flag = line.split('"').nth(1).unwrap();
        let field = line
            .split("config.faults.")
            .nth(1)
            .unwrap()
            .split(' ')
            .next()
            .unwrap();
        let bit = fields.iter().position(|x| *x == field).unwrap();
        println!("\tstate[2]=0\n\tif id_arg(edit state: state.as_mut_slice(), arg: {}, done: false)!=0 or state[2]!={}: return false",lit(flag.as_bytes()),1u32<<bit);
    }
    println!("\tif id_arg(edit state: state.as_mut_slice(), arg: b\"--port\", done: false)!=0: return false\n\tif id_arg(edit state: state.as_mut_slice(), arg: b\"65535\", done: false)!=0 or state[1]!=65535: return false\n\tif id_arg(edit state: state.as_mut_slice(), arg: b\"--account\", done: false)!=0: return false\n\tif id_arg(edit state: state.as_mut_slice(), arg: b\"alice\", done: false)!=1: return false\n\treturn id_arg(edit state: state.as_mut_slice(), arg: b\"\", done: true)==2");
}
