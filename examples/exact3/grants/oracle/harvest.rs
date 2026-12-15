// Installed only in the scratch collector. Public answers come from the
// separate, unmodified dependency. Translate only types from the test copy.
use crate::{policy::*, FetchTarget, Grant, GrantSet, Operation};
use exact_grants as r;
use serde_json::json;
#[cfg(test)]
use serde_json::Value;
use std::io::Write;

fn emit(tag: &str, a: &[u8], b: &[u8], num: u32, expected: &[u8]) {
    let thread = std::thread::current();
    let row = json!([thread.name().unwrap_or("seed"), tag, a, b, num, expected]);
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::env::var("GR_VECTORS").unwrap())
        .unwrap();
    writeln!(file, "{row}").unwrap();
}
fn yes(tag: &str, a: &str, b: &str, num: u32, v: bool) {
    emit(tag, a.as_bytes(), b.as_bytes(), num, &[v as u8]);
}
fn msg(tag: &str, a: &str, b: &str, num: u32, v: Result<String, String>) {
    let mut bytes = vec![v.is_ok() as u8];
    bytes.extend(v.unwrap_or_else(|e| e).as_bytes());
    emit(tag, a.as_bytes(), b.as_bytes(), num, &bytes);
}
pub fn service(s: &str) {
    yes("service", s, "", 0, r::is_service_type(s));
}
pub fn name(s: &str) {
    yes("name", s, "", 0, r::valid_name(s));
}
pub fn host(s: &str, dev: bool) {
    yes("local", s, "", dev as u32, r::is_local_network(s, dev));
    yes("metadata", s, "", 0, r::is_cloud_metadata(s));
}
pub fn digest(s: &[u8]) {
    emit(
        "sha",
        s,
        &[],
        0,
        r::sha256::hex_digest(&r::sha256::sha256(s)).as_bytes(),
    );
}
pub fn component(s: &str) {
    msg(
        "component",
        s,
        "",
        0,
        r::WindowsPath::validate_component(s)
            .map(|_| String::new())
            .map_err(|e| e.to_string()),
    );
}
pub fn windows(s: &str, n: bool) {
    msg(
        "windows",
        s,
        "",
        n as u32,
        r::WindowsPath::parse(s, n)
            .map(|p| p.spelling())
            .map_err(|e| e.to_string()),
    );
}
pub fn path(s: &str) {
    msg(
        "path",
        s,
        "",
        0,
        r::PathPrefix::new(s)
            .map(|p| p.to_string())
            .ok_or_else(String::new),
    );
}
fn raw(p: &crate::PathPrefix) -> String {
    let s = p.to_string();
    if s.starts_with('"') {
        serde_json::from_str(&s).unwrap()
    } else {
        s
    }
}
pub fn cover(p: &crate::PathPrefix, s: &str) {
    let a = raw(p);
    yes("cover", &a, s, 0, r::PathPrefix::new(&a).unwrap().covers(s));
}
pub fn mapping(s: &str, real: &str) {
    let spec = format!("fs.write {}", serde_json::to_string(s).unwrap());
    let mapped = r::GrantSet::parse(&spec).unwrap().map_fs(|_| real.into());
    msg("map", &spec, real, 0, Ok(labels(&mapped)));
}
pub fn origin(s: &str) {
    if let Ok(o) = r::origin_of(s) {
        let reply = format!("{}\0{}\0{}", o.scheme, o.host, o.port);
        emit(
            "executor",
            s.as_bytes(),
            reply.as_bytes(),
            0,
            format!("{}://{}:{}", o.scheme, o.host, o.port).as_bytes(),
        );
    }
    msg(
        "origin",
        s,
        "",
        0,
        r::origin_of(s).map(|o| format!("{}://{}:{}", o.scheme, o.host, o.port)),
    );
}
pub fn spawn(s: &str) {
    msg(
        "spawn",
        s,
        "",
        0,
        r::process::SpawnTarget::parse(s).map(|_| String::new()),
    );
}
pub fn admit(t: &crate::process::SpawnTarget, p: &str) {
    let s = match t {
        crate::process::SpawnTarget::Name(n) => format!("path:{n}"),
        crate::process::SpawnTarget::Path(p) => raw(p),
    };
    yes(
        "admit",
        &s,
        p,
        0,
        r::process::SpawnTarget::parse(&s).unwrap().admits(p),
    );
}
pub fn line(s: &str) {
    yes("line", s, "", 0, r::process::is_process_line(s));
}
pub fn validate(s: &str) {
    msg(
        "validate",
        s,
        "",
        0,
        r::process::validate(s).map(|_| String::new()),
    );
}
pub fn process(s: &str, p: &str) {
    use r::process::*;
    yes("spawns", s, p, 0, spawns(s));
    for (mode, items) in [
        (0, admitting(s, p).into_iter().collect()),
        (2, login_variables(s)),
        (3, held_secrets(s)),
    ] {
        for i in 0..=items.len() {
            msg(
                "process",
                s,
                p,
                (i as u32) * 8 + mode,
                items.get(i).map(|s| s.to_string()).ok_or_else(String::new),
            );
        }
    }
    msg("twice", s, p, 0, named_twice(s).ok_or_else(String::new));
}
pub fn presence_line(s: &str) {
    msg(
        "presence_line",
        s,
        "",
        0,
        r::line_presence(s)
            .map(|(name, p)| format!("{name} {}", p.line_words()))
            .ok_or_else(String::new),
    );
}
pub fn presence(words: &[&str]) {
    msg(
        "presence",
        &words.join(" "),
        "",
        0,
        r::presence_words(words).map(|p| p.map(|v| v.line_words()).unwrap_or_default()),
    );
}
fn labels(g: &r::GrantSet) -> String {
    g.iter()
        .map(r::policy::canonical_grant_label)
        .collect::<Vec<_>>()
        .join("\n")
}
pub fn parse(s: &str) {
    msg("parse", s, "", 0, r::GrantSet::parse(s).map(|g| labels(&g)));
}
fn o(x: &crate::Origin) -> r::Origin {
    r::Origin::new(&x.scheme, &x.host, x.port)
}
fn target(t: &FetchTarget) -> r::FetchTarget {
    match t {
        FetchTarget::Origin(x) => r::FetchTarget::Origin(o(x)),
        FetchTarget::Subdomains(x) => r::FetchTarget::Subdomains(o(x)),
        FetchTarget::Scheme(s) => r::FetchTarget::Scheme(s.clone()),
        FetchTarget::LocalNetwork { loopback } => r::FetchTarget::LocalNetwork {
            loopback: *loopback,
        },
    }
}
fn grant(g: &Grant) -> r::Grant {
    use r::Grant as G;
    match g {
        Grant::Fetch(x) => G::Fetch(o(x)),
        Grant::FetchScheme(x) => G::FetchScheme(x.clone()),
        Grant::FetchSubdomains(x) => G::FetchSubdomains(o(x)),
        Grant::WebSocket(x) => G::WebSocket(o(x)),
        Grant::WebSocketScheme(x) => G::WebSocketScheme(x.clone()),
        Grant::WebSocketSubdomains(x) => G::WebSocketSubdomains(o(x)),
        Grant::FetchLocalNetwork { loopback } => G::FetchLocalNetwork {
            loopback: *loopback,
        },
        Grant::WebSocketLocalNetwork { loopback } => G::WebSocketLocalNetwork {
            loopback: *loopback,
        },
        Grant::FetchMethods { target: t, methods } => G::FetchMethods {
            target: target(t),
            methods: methods
                .iter()
                .map(|m| r::HttpMethod::parse(m.as_str()).unwrap())
                .collect(),
        },
        Grant::FsRead(p) => G::FsRead(r::PathPrefix::new(&raw(p)).unwrap()),
        Grant::FsWrite(p) => G::FsWrite(r::PathPrefix::new(&raw(p)).unwrap()),
        Grant::SqliteOpen(p) => G::SqliteOpen(r::PathPrefix::new(&raw(p)).unwrap()),
        Grant::EnvRead(x) => G::EnvRead(x.clone()),
        Grant::SecretKeep(x) => G::SecretKeep(x.clone()),
        Grant::StorageKv(x) => G::StorageKv(x.clone()),
        Grant::NativeModule { module, ops } => G::NativeModule {
            module: module.clone(),
            ops: ops.clone(),
        },
    }
}
fn set(g: &GrantSet) -> r::GrantSet {
    g.iter().fold(r::GrantSet::none(), |s, g| s.with(grant(g)))
}
pub fn under(host: &str, suffix: &str) {
    yes(
        "under",
        host,
        suffix,
        0,
        r::subsumes::origin_covered_by_subdomains(
            &r::Origin::new("https", host, 443),
            &r::Origin::new("https", suffix, 443),
        ),
    );
}
pub fn sub(w: &GrantSet, n: &GrantSet) {
    let (w, n) = (set(w), set(n));
    yes("sub", &labels(&w), &labels(&n), 0, w.subsumes(&n));
}
pub fn single(w: &Grant, n: &Grant) {
    let (w, n) = (grant(w), grant(n));
    yes(
        "single",
        &r::policy::canonical_grant_label(&w),
        &r::policy::canonical_grant_label(&n),
        0,
        r::subsumes::grant_subsumes(&w, &n),
    );
}
pub fn one(w: &GrantSet, n: &Grant) {
    let (w, n) = (set(w), grant(n));
    yes(
        "sub",
        &labels(&w),
        &r::policy::canonical_grant_label(&n),
        0,
        r::subsumes::set_subsumes_grant(&w, &n),
    );
}
pub fn permit(s: &GrantSet, op: &Operation) {
    use r::Operation as O;
    let (f, a, b, op) = match op {
        Operation::Fetch { origin: x } => (
            1,
            format!("{}://{}:{}", x.scheme, x.host, x.port),
            String::new(),
            O::Fetch { origin: o(x) },
        ),
        Operation::FetchMethod {
            origin: x,
            method: m,
        } => (
            1,
            format!("{}://{}:{}", x.scheme, x.host, x.port),
            m.as_str().into(),
            O::FetchMethod {
                origin: o(x),
                method: r::HttpMethod::parse(m.as_str()).unwrap(),
            },
        ),
        Operation::WebSocket { origin: x } => (
            2,
            format!("{}://{}:{}", x.scheme, x.host, x.port),
            String::new(),
            O::WebSocket { origin: o(x) },
        ),
        Operation::FsRead { path: x } => {
            (3, x.clone(), String::new(), O::FsRead { path: x.clone() })
        }
        Operation::FsWrite { path: x } => {
            (4, x.clone(), String::new(), O::FsWrite { path: x.clone() })
        }
        Operation::EnvRead { name: x } => {
            (5, x.clone(), String::new(), O::EnvRead { name: x.clone() })
        }
        Operation::SqliteOpen { path: x } => (
            6,
            x.clone(),
            String::new(),
            O::SqliteOpen { path: x.clone() },
        ),
        Operation::SecretKeep { name: x } => (
            7,
            x.clone(),
            String::new(),
            O::SecretKeep { name: x.clone() },
        ),
        Operation::StorageKv { scope: x } => (
            8,
            x.clone(),
            String::new(),
            O::StorageKv { scope: x.clone() },
        ),
        Operation::NativeModule { module: x, op: y } => (
            9,
            x.clone(),
            y.clone(),
            O::NativeModule {
                module: x.clone(),
                op: y.clone(),
            },
        ),
    };
    let set = set(s);
    yes(
        "permit",
        &labels(&set),
        &format!("{a}\0{b}"),
        f,
        set.permits(&op),
    );
}
use r::policy as rp;
use std::cell::RefCell;
use std::collections::BTreeMap;
thread_local! {
    static POLICIES:RefCell<BTreeMap<String,String>>=RefCell::new(BTreeMap::new());
    static RESOLVED:RefCell<BTreeMap<String,(String,rp::ResolvedPolicy)>>=RefCell::new(BTreeMap::new());
}
pub fn policy(s: &str) {
    let p = rp::AppGrantPolicy::parse_json(s);
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::path::Path::new(env!("GR_WORK")).join("typed.jsonl"))
        .unwrap();
    writeln!(file, "{}", json!([s, format!("{p:?}")])).unwrap();
    if let Ok(v) = &p {
        POLICIES.with(|m| m.borrow_mut().insert(format!("{v:?}"), s.into()));
    }
    msg("policy", s, "", 0, p.map(|v| labels(&v.app)));
}
fn digest_key(p: &ResolvedPolicy) -> String {
    r::sha256::hex_digest(&ApprovedDeployRecord::from_artifacts(b"", p).resolved_policy_digest)
}
fn known(p: &ResolvedPolicy) -> (String, rp::ResolvedPolicy) {
    RESOLVED.with(|m| m.borrow()[&digest_key(p)].clone())
}
pub fn graph(p: &AppGrantPolicy, g: &ModuleGraphInput) {
    let src = POLICIES.with(|m| m.borrow().get(&format!("{p:?}")).cloned());
    let mut policy = src
        .as_deref()
        .map(|s| rp::AppGrantPolicy::parse_json(s).unwrap())
        .unwrap_or_else(rp::AppGrantPolicy::empty);
    if src.is_none() {
        assert!(p.app.is_empty() && p.packages.is_empty() && !p.limits.is_empty());
        policy.limits = p
            .limits
            .iter()
            .map(|(k, b)| (k.clone(), budget(b)))
            .collect();
    }
    let src=src.unwrap_or_else(|| {
        let mut limits=BTreeMap::new();
        for (k,b) in &policy.limits {
            let mut spec = json!({"maxCalls":b.max_calls,"maxRequestBytes":b.max_request_bytes,
                "maxResponseBytes":b.max_response_bytes,"maxBytesOut":b.max_bytes_out,"maxConcurrent":b.max_concurrent});
            spec.as_object_mut().unwrap().retain(|_,v| !v.is_null());
            limits.insert(k,spec);
        }
        format!("manual:{}",json!({"version":p.version,"limits":limits}))
    });
    let graph = rp::ModuleGraphInput {
        packages: g.packages.clone(),
        edges: g.edges.clone(),
    };
    let input = json!([graph.packages, graph.edges]).to_string();
    let res = policy.resolve(&graph);
    let answer = res
        .map(|v| {
            let record = rp::ApprovedDeployRecord::from_artifacts(b"", &v);
            let key = r::sha256::hex_digest(&record.resolved_policy_digest);
            let answer = format!(
                "{}\n{}\n{}",
                r::sha256::hex_digest(&record.compile_policy_digest),
                key,
                json!(v.allowed_imports())
            );
            RESOLVED.with(|m| m.borrow_mut().insert(key, (format!("{src}\0{input}"), v)));
            answer
        })
        .map_err(|e| e.join("\n"));
    msg("resolve", &src, &input, 0, answer);
}
pub fn diff(a: &ResolvedPolicy, b: &ResolvedPolicy) {
    let (x, p) = known(a);
    let (y, q) = known(b);
    let d = rp::diff_resolved(&p, &q);
    let mut answer = vec![];
    for (i, group) in [
        &d.added,
        &d.widened,
        &d.content_changed,
        &d.narrowed,
        &d.removed,
    ]
    .iter()
    .enumerate()
    {
        for row in group.iter() {
            answer.push(format!("{i}\t{}\t{}", row.scope, row.detail));
        }
    }
    msg(
        "diff",
        &x,
        &y,
        d.requires_human_approval() as u32,
        Ok(answer.join("\n")),
    );
}
fn budget(s: &CarrierBudgetSpec) -> rp::CarrierBudgetSpec {
    rp::CarrierBudgetSpec {
        max_calls: s.max_calls,
        max_request_bytes: s.max_request_bytes,
        max_response_bytes: s.max_response_bytes,
        max_bytes_out: s.max_bytes_out,
        max_concurrent: s.max_concurrent,
    }
}
pub fn ota(c: &StoreCeiling, p: &ResolvedPolicy) {
    let (x, v) = known(p);
    let store = rp::StoreCeiling {
        app: set(&c.app),
        runner_entitlements: c
            .runner_entitlements
            .iter()
            .map(|e| rp::RunnerEntitlement {
                cap: e.cap.clone(),
                target: e.target.clone(),
            })
            .collect(),
        limits: c
            .limits
            .iter()
            .map(|(k, b)| (k.clone(), budget(b)))
            .collect(),
    };
    let ent = c
        .runner_entitlements
        .iter()
        .map(|e| format!("{} {}", e.cap, e.target))
        .collect::<Vec<_>>()
        .join("\n");
    let limits = c
        .limits
        .iter()
        .map(|(k, b)| {
            json!([
                k,
                b.max_calls,
                b.max_request_bytes,
                b.max_response_bytes,
                b.max_bytes_out,
                b.max_concurrent
            ])
        })
        .collect::<Vec<_>>();
    let input = format!("{}\0{}\0{}", labels(&store.app), ent, json!(limits));
    msg(
        "ota",
        &x,
        &input,
        0,
        rp::validate_ota_ceiling(&store, &v)
            .map(|_| String::new())
            .map_err(|e| e.join("\n")),
    );
}
pub fn load(r: &ApprovedDeployRecord, s: &[u8], p: &ResolvedPolicy) {
    let (x, v) = known(p);
    let record = rp::ApprovedDeployRecord {
        ibc_sha256: r.ibc_sha256,
        compile_policy_digest: r.compile_policy_digest,
        resolved_policy_digest: r.resolved_policy_digest,
    };
    let mut data = Vec::new();
    data.extend(r.ibc_sha256);
    data.extend(r.compile_policy_digest);
    data.extend(r.resolved_policy_digest);
    data.extend(s);
    let result = record.verify_module_load(s, &v);
    let mut answer = vec![result.is_ok() as u8];
    answer.extend(result.err().unwrap_or_default().as_bytes());
    emit("load", x.as_bytes(), &data, 0, &answer);
}
pub fn binding(p: &ResolvedPolicy, principal: &str, cap: &str) {
    let (x, v) = known(p);
    yes(
        "binding",
        &x,
        &format!("{principal}\0{cap}"),
        0,
        v.allows_capability_binding(principal, cap),
    );
}
#[test]
fn fixtures_and_seed() {
    let fixture: Value = serde_json::from_str(include_str!(concat!(
        env!("RUST_TREE"),
        "/grants/tests/fixtures/grants.json"
    )))
    .unwrap();
    for entry in fixture.as_array().unwrap() {
        let spec = entry["spec"].as_str().unwrap();
        parse(spec);
        let result = r::GrantSet::parse(spec);
        if result.is_ok() != entry["ok"].as_bool().unwrap() {
            println!("fixture differs: {spec:?}");
        }
        for (field, f) in [("fetch", 1), ("websocket", 2), ("fs", 3), ("nativeFs", 3)] {
            for query in entry[field].as_array().into_iter().flatten() {
                let (id, target) = if f < 3 {
                    (f, query[0].as_str().unwrap())
                } else {
                    (
                        if query[0] == "fs.read" { 3 } else { 4 },
                        query[1].as_str().unwrap(),
                    )
                };
                let op = match id {
                    1 => r::Operation::Fetch {
                        origin: r::origin_of(target).unwrap(),
                    },
                    2 => r::Operation::WebSocket {
                        origin: r::origin_of(target).unwrap(),
                    },
                    3 => r::Operation::FsRead {
                        path: target.into(),
                    },
                    _ => r::Operation::FsWrite {
                        path: target.into(),
                    },
                };
                let got = result.as_ref().is_ok_and(|g| g.permits(&op));
                yes("fixture", spec, target, id, got);
            }
        }
    }
    for s in [
        "https://[2001:0db8:0:0:0:0:0:1]",
        "http://[::ffff:1.2.3.4]",
        "https://münchen.de",
        "http://127.1",
        "https://%65Xample.com",
        "https://%c3%a9xample.com",
        "https://Ａ.example",
        "https://example。test",
        "custom://example.com:8080",
        "https:example.test",
        "http:/example.test/",
        "https://xn--.test",
        "https://xn--a.test",
        "https://éxample.com",
        "https://á.example",
        "https://Å.example",
        "https://Å.example",
        "https://bücher.example",
        "https://BÜCHER.example",
        "https://faß.de",
        "https://Σίσυφος.example",
        "https://한.example",
        "https://हिन्दी.example",
        "https://مثال.إختبار",
        "https://例え.テスト",
        "https://́xample.com",
        "https://a\u{200d}b.com",
        "https://a\u{200c}b.com",
        "https://a\u{00ad}b.com",
        "https://aא.test",
        "https://1א.test",
        "https://123.مثال",
        "https://א1١.com",
        "https://à̕.example",
        "https://xn--fa-hia.de",
        "https://xn--e1afmkfd.xn--p1ai",
        "no-scheme",
        "custom:path",
        "custom://EXAMPLE.com:123/x",
        "file:///path",
        "file://localhost/path",
        "file://user@host/path",
        "file://host:8080/path",
        "file://C:/test",
        "file://D|/test",
        "file://[::1]/",
        "file://e..x/path",
        "file://%6cocalhost/path",
        "file://localhost./path",
        "file://[",
        "file://999/",
        "custom://x..y:80",
        "custom://x..y",
        "custom://user@",
        "custom://user@:1",
        "OTHER://A",
        "custom://invalid host",
        r"custom://x\y:8",
        "custom://:90",
        "custom://[::1]",
        "https://[::1]:x",
        "https://bad host:x",
        "https://x%00:80000",
        "https://%2f:bad",
        "https://a..b:bad",
        "https://a..b:000",
        "https://:x",
        "https://x y",
        "https://a^.test",
        "https://x|y",
        "https://a[b",
        "https://z]",
        "https://a<b",
        "https://[a:1]:99999",
        "http://[bad",
        "http://[::1]bad:3",
        "http://[::1]bad",
        "https://%20",
        "https://a%2fb",
        "http://%00",
        "https://@",
        "https://x@a@b",
        "https://a..b:42",
        "http://x%3Ay",
        "http://a%5B",
        "https://%31%32%37.1",
        "custom://é.test:88/x",
        "custom://example.org",
        "file://server/name",
        "https://x.org:65536",
        "https://x.org:65535",
        "https://x.org:0",
        "https://",
        "https://%ff.example",
        "https://a%2fb.org",
        "https://127.1",
        "https://[::1]:7/",
        "  https://ExAMPle.COM  ",
        "htt\tps://exa\nmple.com",
        "https://a..b",
        "https://.example",
        "https://user:pass@site.example/path",
        "https://[::ffff:192.0.2.1]",
        "https://xn--example-tge.com",
        "https://xn--abc-.test",
        "https://a%2Eb.com",
        "https://%65%CC%81xample.com",
        "https://a.b.:",
        "https://xn--bcher-kva.example",
    ] {
        origin(s);
    }
    for bad in [
        "",
        "{",
        "[",
        "{\"version\":1,}",
        "[1,]",
        "[] x",
        "{bad:1}",
        "{\"key\" 2}",
        "[1 2]",
        "{\"x\":1 \"y\":2}",
        "{\"x\":}",
        "{\"a\":",
        "{\n  \"version\":1,\n}",
    ] {
        policy(bad);
    }
    for bad in [
        r#"{"version":1e999}"#,
        r#"{"version":truX}"#,
        r#"{"version":falsX}"#,
        r#"{"version":nulX}"#,
        r#"{"version":1e-999}"#,
        r#"{"version":00}"#,
        r#"{"version":-01}"#,
        r#"{"version":-}"#,
        r#"{"version":1.}"#,
        r#"{"version":1e}"#,
        r#"{"version":1e+}"#,
        r#"{"version":1F}"#,
        r#"{"version":trueX}"#,
        r#"{"version":1,"app":"\u12g4"}"#,
        r#"{"\u0q00":1}"#,
        r#"{"app":"\ud800\u000z"}"#,
        r#"{"app":"\u12"#,
        r#"{"app":"\ud800\u1"#,
        r#"1e"#,
        r#"1e+"#,
        r#"1."#,
        r#"-"#,
        r#"[0x]"#,
        r#"[nulltrue]"#,
        r#"truex"#,
        r#"1xy"#,
        r#"{"version":1.234e+45}"#,
        r#"{"version":0e999}"#,
    ] {
        policy(bad);
    }
    // Exercise all decimal exponents that can straddle the binary64 limit.
    for power in 289..=308 {
        let factor = format!("1e{power}").parse::<f64>().unwrap();
        let (mut lo, mut hi) = (1u64, u64::MAX);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if (mid as f64 * factor).is_infinite() {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        for first in [lo - 1, lo, lo + 1] {
            policy(&format!(r#"{{"version":{first}e{power}}}"#));
        }
    }
    for num in [
        "1.7976931348623157e308",
        "1.7976931348623158e308",
        "1.79769313486231589e308",
        "1.7976931348623158079e308",
        "1e99999999999999999",
        "1e2147483647",
        "1e2147483648",
        "0.0e999999999999999999",
        "1e-999999999999999999",
        "-0",
        "18446744073709551615999e288",
        "18446744073709551616.999",
        "0.000001e315",
        "0.000001e314",
        "18446744073709551616",
    ] {
        policy(&format!(r#"{{"version":{num}}}"#));
    }
    for text in [
        "null",
        "{}",
        r#"{"version":1,"unexpected":0}"#,
        r#"{"version":1,"version":2}"#,
        r#"{"version":1,"app":null}"#,
        r#"{"version":1,"packages":[]}"#,
        r#"{"version":1,"packages":{"":{}}}"#,
        r#"{"version":1,"packages":{"app":{}}}"#,
        r#"{"version":1,"limits":0}"#,
        r#"{"version":1,"packages":{"x\n":{}}}"#,
        r#"{"version":1,"app":[]}"#,
        r#"{"version":1,"app":[{"cap":"env.read","name":"\uD83D\uDE00"}]}"#,
        r#"{"version":1,"app":"\ud800z"}"#,
        r#"{"version":1,"app":"\ud800\u0000"}"#,
        r#"{"version":1,"app":"\udfff"}"#,
        r#"{"version":1,"app":"\q"}"#,
        "{\"version\":1,\"app\":\"\x01\"}",
    ] {
        policy(text);
    }
    for d in [126, 127, 128] {
        policy(&format!("{}{}", "[".repeat(d), "]".repeat(d)));
    }
    for spec in [
        json!(0),
        json!({"unrecognized":0}),
        json!({"grants":false}),
        json!({"allowImporters":1}),
        json!({"allowImporters":[""]}),
        json!({"allowImporters":[0]}),
        json!({"injectGlobals":{}}),
        json!({"injectGlobals":["unknown"]}),
        json!({"injectGlobals":[true]}),
        json!({"grants":[{"cap":"device.camera","target":"x"}]}),
        json!({"limits":false}),
    ] {
        policy(&json!({"version":1,"packages":{"x":spec}}).to_string());
    }
    for fam in [
        "net.fetch",
        "native.module",
        "fs.read",
        "fs.write",
        "env.read",
        "unknown",
    ] {
        for spec in [
            json!(false),
            json!({"x":1}),
            json!({"maxConcurrent":4294967296u64}),
            json!({"maxConcurrent":4294967295u64}),
            json!({"maxRequestBytes":0}),
            json!({"maxResponseBytes":0}),
            json!({"maxBytesOut":1}),
            json!({"maxCalls":-1}),
            json!({"maxCalls":u64::MAX}),
        ] {
            policy(&json!({"version":1,"limits":{(fam):spec}}).to_string());
        }
    }
    for cap in ["net.fetch", "net.websocket"] {
        for target in [
            json!(1),
            json!({}),
            json!({"kind":"?"}),
            json!({"kind":"scheme"}),
            json!({"kind":"scheme","scheme":"ftp"}),
            json!({"kind":"scheme","scheme":"http"}),
            json!({"kind":"scheme","scheme":""}),
            json!({"kind":"scheme","scheme":"wss:"}),
            json!({"kind":"localNetwork","loopback":null}),
            json!({"kind":"localNetwork","extra":1}),
            json!({"kind":"origin"}),
            json!({"kind":"origin","origin":"https://a@b"}),
            json!({"kind":"origin","origin":"https://*.x.org"}),
            json!({"kind":"origin","origin":"https://x.org"}),
            json!({"kind":"subdomains","origin":"wss://*.example.org"}),
            json!({"kind":"subdomains","origin":"https://*.example.org"}),
            json!({"kind":"subdomains","origin":"https://*.com"}),
        ] {
            policy(&json!({"version":1,"app":[{"cap":cap,"target":target}]}).to_string());
        }
    }
    for cap in [
        "fs.read",
        "fs.write",
        "sqlite.open",
        "secret.keep",
        "storage.kv",
        "env.read",
        "native.module",
        "net.fetch",
        "net.websocket",
        "device.camera",
        "runtime.demo",
        "other",
    ] {
        for entry in [json!({"cap":cap}), json!({"cap":cap,"unknown":1})] {
            policy(&json!({"version":1,"app":[entry]}).to_string());
        }
    }
    for entry in [
        json!(1),
        json!({}),
        json!({"cap":"fs.read","path":"\n"}),
        json!({"cap":"fs.write","path":"bundle:/foo"}),
        json!({"cap":"fs.read","path":"home:/"}),
        json!({"cap":"sqlite.open","path":"relative"}),
        json!({"cap":"env.read","name":"="}),
        json!({"cap":"secret.keep","name":"exact.presence.x"}),
        json!({"cap":"secret.keep","name":"X"}),
        json!({"cap":"storage.kv","scope":"."}),
        json!({"cap":"device.camera","target":""}),
        json!({"cap":"native.module","module":"."}),
    ] {
        policy(&json!({"version":1,"app":[entry]}).to_string());
    }
    for list in [
        json!(0),
        json!([]),
        json!([1]),
        json!([""]),
        json!(["?"]),
        json!(["get"]),
        json!(["GET", "GET", "HEAD"]),
        json!(["a", "b", "a"]),
        json!(["a".repeat(65)]),
    ] {
        policy(&json!({"version":1,"app":[{"cap":"net.fetch","target":{"kind":"localNetwork"},"methods":list}]}).to_string());
        policy(
            &json!({"version":1,"app":[{"cap":"native.module","module":"demo","ops":list}]})
                .to_string(),
        );
    }
    for obj in [
        json!(1),
        json!({}),
        json!({"other":0}),
        json!({"policy":"unknown"}),
        json!({"policy":"user-presence","optional":0}),
        json!({"policy":"user-presence","platform":0}),
        json!({"policy":"user-presence","platform":[1]}),
        json!({"policy":"user-presence","platform":["?"]}),
        json!({"policy":"user-presence","platform":["apple.orWatch"],"optional":true}),
    ] {
        policy(
            &json!({"version":1,"app":[{"cap":"secret.keep","name":"k","presence":obj}]})
                .to_string(),
        );
    }
    // Public constructors allow values outside the validated grant grammar.
    // The metadata is serialized independently of the two reference answers.
    for (version, key, extra) in [(1, "k", "one"), (7, "k\t\nx", "a,b"), (0, "", "")] {
        let mut p = rp::AppGrantPolicy::empty();
        p.version = version;
        p.app_secret_presence.insert(
            key.into(),
            r::Presence {
                policy: r::Policy::UserPresence,
                optional: true,
                words: vec![extra.into(), "a\tb".into()],
            },
        );
        let left = json!({"version":version,"app":[],"count":0,"packages":{},"presence":{(key):[9,extra,"a\tb"]}});
        let a = p.resolve(&rp::ModuleGraphInput::default()).unwrap();
        p.app_secret_presence.get_mut(key).unwrap().optional = false;
        let right = json!({"version":version,"app":[],"count":0,"packages":{},"presence":{(key):[1,extra,"a\tb"]}});
        let b = p.resolve(&rp::ModuleGraphInput::default()).unwrap();
        let mut result = Vec::new();
        for v in [&a, &b] {
            let record = rp::ApprovedDeployRecord::from_artifacts(b"", v);
            result.extend(record.compile_policy_digest);
            result.extend(record.resolved_policy_digest);
        }
        let diff = rp::diff_resolved(&a, &b);
        assert_eq!(diff.narrowed.len(), 1);
        result.extend([b'3', 254]);
        result.extend(diff.narrowed[0].scope.as_bytes());
        result.push(254);
        result.extend(diff.narrowed[0].detail.as_bytes());
        emit(
            "typed",
            left.to_string().as_bytes(),
            right.to_string().as_bytes(),
            diff.requires_human_approval() as u32,
            &result,
        );
    }
    for word in ["", "a,b", "x\0y", "α\tβ", "\n"] {
        let g = r::Grant::NativeModule {
            module: "mod".into(),
            ops: Some([word.to_owned()].into()),
        };
        let set = r::GrantSet::none().with(g.clone());
        for op in [word, "a", "x"] {
            let allowed = set.permits(&r::Operation::NativeModule {
                module: "mod".into(),
                op: op.into(),
            });
            let text = format!("mod{:08x}{word}", word.len());
            emit(
                "rawop",
                text.as_bytes(),
                op.as_bytes(),
                allowed as u32,
                rp::canonical_grant_label(&g).as_bytes(),
            );
        }
    }
    for i in 0..5 {
        let cap = |v: u8| {
            let mut budget = rp::CarrierBudgetSpec::default();
            let value = (v != 0).then_some(u64::from(v.saturating_sub(1)));
            match i {
                0 => budget.max_calls = value,
                1 => budget.max_request_bytes = value,
                2 => budget.max_response_bytes = value,
                3 => budget.max_bytes_out = value,
                _ => budget.max_concurrent = value.map(|v| v as u32),
            }
            budget
        };
        for x in 0..4 {
            for y in 0..4 {
                emit(
                    "ceiling",
                    &[x],
                    &[y],
                    i,
                    &[cap(x).is_within_ceiling(&cap(y)) as u8],
                );
            }
        }
    }
    for bits in 0..32 {
        let mut d = rp::PolicyDiff::default();
        for (i, section) in [
            &mut d.added,
            &mut d.widened,
            &mut d.content_changed,
            &mut d.narrowed,
            &mut d.removed,
        ]
        .into_iter()
        .enumerate()
        {
            if bits & (1 << i) != 0 {
                section.push(rp::DiffEntry {
                    scope: String::new(),
                    detail: String::new(),
                });
            }
        }
        emit(
            "diffhas",
            b"",
            b"",
            bits,
            &[d.requires_human_approval() as u8, d.is_empty() as u8],
        );
    }
    for (kind, names) in [
        (0, vec!["", "b", "aa", "\0", ",x", "α"]),
        (1, vec!["", "abc", "ftp", "http", "https", "ws", "zz"]),
    ] {
        for x in &names {
            for y in &names {
                let grant = |s: &str| {
                    if kind == 0 {
                        r::Grant::NativeModule {
                            module: String::new(),
                            ops: Some([s.to_owned()].into()),
                        }
                    } else {
                        r::Grant::FetchScheme(s.to_owned())
                    }
                };
                let set = r::GrantSet::none().with(grant(x)).with(grant(y));
                let pos = if set.iter().count() == 1 {
                    2
                } else {
                    set.iter().position(|g| g == &grant(y)).unwrap()
                };
                let payload = |s: &str| {
                    if kind == 0 {
                        format!("{:08x}{s}", s.len())
                    } else {
                        s.to_owned()
                    }
                };
                emit(
                    "position",
                    payload(x).as_bytes(),
                    payload(y).as_bytes(),
                    kind,
                    &[pos as u8],
                );
            }
        }
    }
    for policy in r::Policy::ALL {
        for optional in [false, true] {
            for names in [
                vec![],
                vec![""],
                vec![
                    "",
                    "🐝",
                    "a,b",
                    "x\0z",
                    "ß",
                    "a,b",
                    " ",
                    "apple.orWatch",
                    "9",
                ],
            ] {
                let p = r::Presence {
                    policy,
                    optional,
                    words: names.iter().map(|s| s.to_string()).collect(),
                };
                let mut words = Vec::new();
                for name in &names {
                    words.extend(name.bytes());
                    words.push(255);
                }
                for query in ["", "a,b", "missing", "x\0z", "9"] {
                    let mut answer = vec![p.has(query) as u8];
                    answer.extend(p.line_words().bytes());
                    emit(
                        "publicwords",
                        &words,
                        query.as_bytes(),
                        (policy as u32 + 1) | ((optional as u32) << 3),
                        &answer,
                    );
                }
            }
        }
    }
    // Capture the Rust panic as its own result. Only the integration
    // adapter turns a K refusal back into a panic.
    for (drive, names) in [
        (b'C', vec!["a", "b"]),
        (b'x', vec![]),
        (255, vec!["/", "", "x/y", "\0"]),
    ] {
        let w = r::WindowsPath {
            drive,
            parts: names.iter().map(|n| n.to_string()).collect(),
        };
        let mut parts = vec![drive];
        for name in &names {
            parts.extend(name.bytes());
            parts.push(255);
        }
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        for n in
            (0..=w.parts.len() + 1).chain([u32::MAX as usize, u32::MAX as usize + 1, usize::MAX])
        {
            let answer = std::panic::catch_unwind(|| w.prefix(n));
            let mut z = vec![answer.is_ok() as u8];
            if let Ok(text) = answer {
                z.extend(text.bytes());
            }
            emit(
                "prefix",
                &parts,
                &u64::try_from(n).unwrap().to_le_bytes(),
                0,
                &z,
            );
        }
        std::panic::set_hook(hook);
    }
    for name in ["", "a/b", "pos\0t", "..", "😃", "/bin", "path:sh"] {
        let target = r::process::SpawnTarget::Name(name.to_string());
        for call in [name.to_string(), format!("path:{name}"), "path:sh".into()] {
            yes("target", name, &call, 1, target.admits(&call));
        }
    }
    for path in ["doc:/sandbox", "home:/", "app:/", "/", "C:/dir"] {
        let target = r::process::SpawnTarget::Path(r::PathPrefix::new(path).unwrap());
        for call in [path.to_string(), format!("{path}/tool"), "path:bin".into()] {
            yes("target", path, &call, 0, target.admits(&call));
        }
    }
    // Overlapping errors distinguish a wrong refusal from a correct one.
    for n in [254, 255, 256] {
        let leaf = "x".repeat(n);
        for part in [
            &leaf,
            &format!("NUL.{leaf}"),
            &format!("{leaf}."),
            &format!("{leaf}?"),
        ] {
            component(part);
            for path in [
                format!("Z:/{part}/.."),
                format!("Z:/../{part}"),
                format!("?:/{part}"),
            ] {
                windows(&path, true);
                windows(&path, false);
            }
        }
    }
    for item in [
        "CON", "prn.TXT", "aux", "CLOCK$", "COM0", "LPT9", "COM¹", "LPT²", "COM³", "COM10",
        "a\x7f", "a\u{9f}", "a\u{a0}", "a|", "a<", "a>", "a\"", "a*", "a\\", "a:", "a\0",
    ] {
        component(item);
    }
    for item in [
        "process.spawn doc:/.. extra",
        "process.spawn doc:/../",
        "process.spawn path:../a",
        "process.spawn path:.",
        "process.spawn path:..",
        "process.spawn path:\0",
        "process.spawn home:/",
        "secret.hold presence:? extra",
        "secret.hold presence:?",
        "secret.hold ?",
        "env.read login:9",
        "env.read login:_Z9",
        "env.read login:-",
    ] {
        validate(item);
        line(item);
    }
    for text in [
        r#"{"version":0,"packages":0,"app":0,"limits":false}"#,
        r#"{"version":1,"packages":0,"app":0,"limits":false}"#,
        r#"{"version":1,"packages":0,"app":[],"limits":false}"#,
        r#"{"version":1,"app":[{"cap":"env.read","name":"","bad":false}]}"#,
        r#"{"version":1,"app":[{"cap":"net.fetch","target":4,"methods":false}]}"#,
        r#"{"version":1,"app":[{"cap":"secret.keep","name":"?","presence":false}]}"#,
        r#"{"version":1,"packages":{"x":{"grants":false,"injectGlobals":false,"allowImporters":false}}}"#,
    ] {
        policy(text);
    }
    for prefix in ["a", "1", "-"] {
        for len in [999, 1000, 1001] {
            origin(&format!("https://{prefix}{}.א", "a".repeat(len - 1)));
        }
    }
    for middle in ["\u{200c}", "\u{200d}"] {
        origin(&format!("https://ب{middle}َب.test"));
        origin(&format!("https://क्{middle}क.test"));
    }
    for len in [998, 999, 1000, 1001] {
        for prefix in ["\u{ad}", "ﬁ"] {
            origin(&format!("https://{prefix}{}.test", "a".repeat(len)));
        }
    }
    origin("https://a\u{305}\u{300}.example");
    origin("https://\u{200c}.example");
    origin(&format!("https://{}-.א", "a".repeat(1000)));
    origin(&format!("https://{}a.א", "a".repeat(1000)));
    parse("net.fetch \u{1f}custom://example");
    // Independent audit. Keep the request, written grant and JSON surfaces separate.
    for url in [
        "https://\u{ad}xn--a",
        "https://\u{200b}xn--a",
        "https://x\u{ad}n--a.com",
        "https://\u{ad}xn--.com",
        "https://\u{ad}xn--ascii-.com",
        "https://\u{ad}xn--a.com",
        "https://\u{ad}xn--a/",
        "https://xn--9a\u{ad}",
        "https://xn--bcher-kva\u{fb01}.com",
        "https://xn--bcher-kvafi.com",
        "https://xn--zn7c.test",
        "https://xn--zn7c",
        "https://xn--0n7c.test",
        "https://xn--9a",
        "https://*. \u{ad}xn--a.com",
        "https://*.\u{ad}xn--a.com",
        "\u{1f}https://example.com",
        "https://example.com\u{1}",
        "https://example.com",
        "a:b://c",
        "1h://a?b",
        "x:y://*.example.com",
        "https://*.a.com/*",
        "https://\0",
        "x://@",
        "x://a@",
        "x://:@",
        "x://@host:123",
    ] {
        origin(url);
        parse(&format!("net.fetch {url}"));
    }
    for (kind, url) in [
        ("origin", "https://\u{ad}xn--a.com"),
        ("origin", " https://example.com "),
        ("origin", "https://exa\tmple.com"),
        ("origin", "https://example.com\u{1}"),
        ("subdomains", "https://*.exa\tmple.com"),
        ("subdomains", ""),
        ("subdomains", "*://example.com"),
        ("origin", " cu\nstom://example "),
        ("origin", " https://a:4\t43 "),
        ("origin", "htt\nps://exa\rmple.com"),
        ("subdomains", " https://*.example.com "),
    ] {
        policy(
            &json!({"version":1,"app":[{"cap":"net.fetch","target":{"kind":kind,"origin":url}}]})
                .to_string(),
        );
    }
    for doc in [
        "{\"v\nrsion\"1}",
        r#"{"version":[1}"#,
        r#"{"app":[],]verstion":1}"#,
        r#"{"v":"#,
        r#"{"v":1,"#,
        r#"{"v":[1,}"#,
        r#"{"v":[1,]}"#,
        r#"{"v":[}"#,
        r#"{"v":[1"#,
        r#"{"v":[1, "#,
        r#"{"v":1,}"#,
        r#"{"v":["#,
        r#"{"v":1]"#,
    ] {
        policy(doc);
    }
    let audit = AppGrantPolicy::parse_json(r#"{"version":1,"app":[{"cap":"env.read","name":"X"}],"packages":{"p":{"grants":[{"cap":"env.read","name":"X"}],"allowImporters":["app","z"]}}}"#).unwrap();
    for edge in [("z", "p"), ("p", "z"), ("app", "p")] {
        for keys in [vec!["p"], vec!["p", "z"], vec![]] {
            let mut graph = ModuleGraphInput::default();
            for k in keys {
                graph.packages.insert(k.into(), "h1".into());
            }
            graph.edges.insert(edge.0.into(), [edge.1.into()].into());
            let _ = audit.resolve(&graph);
        }
    }
    for addr in [
        "171.255.255.255",
        "172.0.0.0",
        "172.15.255.255",
        "172.16.0.0",
        "172.31.255.255",
        "172.32.0.0",
    ] {
        host(addr, false);
    }
    let narrow = GrantSet::none().with(Grant::FetchLocalNetwork { loopback: false });
    for schemes in [vec!["https"], vec!["http"], vec!["http", "https"]] {
        let mut wider = GrantSet::none();
        for scheme in schemes {
            wider = wider.with(Grant::FetchScheme(scheme.into()));
        }
        sub(&wider, &narrow);
    }
    let restricted = GrantSet::none().with(Grant::FetchMethods {
        target: FetchTarget::Scheme("https".into()),
        methods: [crate::HttpMethod::Get].into(),
    });
    let site = crate::origin_of("https://example.com").unwrap();
    permit(
        &restricted,
        &Operation::Fetch {
            origin: site.clone(),
        },
    );
    permit(
        &restricted,
        &Operation::FetchMethod {
            origin: site,
            method: crate::HttpMethod::Get,
        },
    );
    let modules = GrantSet::none().with(Grant::NativeModule {
        module: "m".into(),
        ops: Some(["run".into()].into()),
    });
    for module in ["m", "n"] {
        permit(
            &modules,
            &Operation::NativeModule {
                module: module.into(),
                op: "run".into(),
            },
        );
    }
    let mut no_response = AppGrantPolicy::empty();
    no_response.limits.insert(
        "fs.write".into(),
        CarrierBudgetSpec {
            max_response_bytes: Some(1),
            ..Default::default()
        },
    );
    graph(&no_response, &ModuleGraphInput::default());
    let modules =
        AppGrantPolicy::parse_json(r#"{"version":1,"app":[{"cap":"native.module","module":"m"}]}"#)
            .unwrap();
    let names = modules.resolve(&ModuleGraphInput::default()).unwrap();
    for cap in ["exact:mod/m", "exact:mod/n"] {
        binding(&names, "app", cap);
    }
    let cycle = AppGrantPolicy::parse_json(r#"{"version":1,"app":[{"cap":"env.read","name":"X"}],"packages":{"a":{"grants":[{"cap":"env.read","name":"X"}]},"b":{"grants":[{"cap":"env.read","name":"X"}]}}}"#).unwrap();
    let mut cycle_graph = ModuleGraphInput::default();
    cycle_graph.packages = [
        ("a".into(), "aaa".into()),
        ("b".into(), "bbb".into()),
        ("c".into(), "".into()),
    ]
    .into();
    cycle_graph.edges = [
        ("a".into(), ["a".into()].into()),
        ("b".into(), ["c".into()].into()),
    ]
    .into();
    let _ = cycle.resolve(&cycle_graph);
    let mut seed = 3650401u32;
    for i in 0..64 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let addr = std::net::Ipv4Addr::from(seed);
        host(&format!("[::ffff:{addr}]"), i % 2 == 0);
        service(&format!("_k{seed}._udp"));
        path(&format!("app:/doc/{seed}"));
        windows(&format!("D:/doc/{seed}/../x"), true);
        name(&"a".repeat(i + 2));
        parse(&format!(
            "env.read V{seed}\nfs.read /d/{i}\nnet.fetch https://x{i}.test"
        ));
        if i < 12 {
            digest(&vec![
                seed as u8;
                [0, 1, 55, 56, 63, 64, 65, 119, 120, 127, 128, 129][i]
            ]);
        }
        let spec = format!("env.read login:X{i}\nsecret.hold k{seed}\nsecret.keep k{seed}");
        process(&spec, "");
        presence(&["user-presence", if i % 2 == 0 { "optional" } else { "bad" }]);
        policy(&format!(
            r#"{{"version":1,"limits":{{"net.fetch":{{"maxCalls":{seed}}}}}}}"#
        ));
    }
    // A small graph exercises both directions of grant, edge, entitlement,
    // integrity and global changes and the ordering of simultaneous refusals.
    let mut g = ModuleGraphInput::default();
    g.packages.insert("sdk".into(), "s".into());
    g.packages.insert("helper".into(), "h".into());
    g.edges.insert("app".into(), ["sdk".into()].into());
    g.edges.insert("sdk".into(), ["helper".into()].into());
    let mut with_empty = g.clone();
    with_empty
        .edges
        .insert("helper".to_owned(), Default::default());
    for doc in [
        r#"{"version":1,"app":[{"cap":"device.camera","target":"z"},{"cap":"device.camera","target":"a"},{"cap":"runtime.demo","target":"b"}]}"#,
        r#"{"version":1,"app":[{"cap":"native.module","module":"alpha","ops":["one"]},{"cap":"native.module","module":"beta","ops":["two"]}]}"#,
        r#"{"version":1,"app":[{"cap":"native.module","module":"alpha","ops":["one"]},{"cap":"native.module","module":"alpha","ops":["two"]}]}"#,
        r#"{"version":1,"app":[{"cap":"secret.keep","name":"token","presence":{"policy":"user-presence"}}]}"#,
    ] {
        let policy = AppGrantPolicy::parse_json(doc).unwrap();
        let _ = policy.resolve(&with_empty);
    }
    let empty = AppGrantPolicy::parse_json(r#"{"version":1}"#)
        .unwrap()
        .resolve(&g)
        .unwrap();
    let doc = r#"{"version":1,"app":[{"cap":"fs.read","path":"/a"},{"cap":"device.camera","target":"photo"}],"packages":{"sdk":{"injectGlobals":["WebSocket"],"grants":[{"cap":"fs.read","path":"/a/b"}]}}}"#;
    let mut prior = empty.clone();
    for src in [
        r#"{"version":1,"app":[{"cap":"secret.keep","name":"a","presence":{"policy":"device-credential"}}]}"#,
        r#"{"version":1,"app":[{"cap":"secret.keep","name":"a","presence":{"policy":"biometry-any"}}]}"#,
        r#"{"version":1,"app":[{"cap":"secret.keep","name":"b","presence":{"policy":"user-presence"}}]}"#,
        r#"{"version":1,"app":[{"cap":"env.read","name":"X"}]}"#,
        r#"{"version":1,"app":[{"cap":"env.read","name":"Y"}]}"#,
    ] {
        let next = AppGrantPolicy::parse_json(src)
            .unwrap()
            .resolve(&g)
            .unwrap();
        let _ = diff_resolved(&prior, &next);
        let _ = diff_resolved(&next, &prior);
        prior = next;
    }
    let rich = AppGrantPolicy::parse_json(doc).unwrap();
    let resolved = rich.resolve(&g).unwrap();
    let _ = diff_resolved(&empty, &resolved);
    let _ = diff_resolved(&resolved, &empty);
    let _ = diff_resolved(&resolved, &resolved);
    let _ = validate_ota_ceiling(&StoreCeiling::default(), &resolved);
    let record = ApprovedDeployRecord::from_artifacts(b"abc", &empty);
    let _ = record.verify_module_load(b"abc", &resolved);
    g.packages.clear();
    assert!(rich.resolve(&g).is_err());
    for v in [
        "18446744073709551615",
        "18446744073709551616",
        "-1",
        "1.25",
        "null",
    ] {
        policy(&format!(
            r#"{{"version":1,"limits":{{"net.fetch":{{"maxCalls":{v}}}}}}}"#
        ));
    }
}

pub fn projection(s: &GrantSet, f: u32) {
    let reference = set(s);
    let result = match f {
        5 => reference.readable_env(),
        7 => reference.kept_secrets(),
        8 => reference.kv_scopes(),
        _ => unreachable!(),
    };
    emit(
        "projection",
        labels(&reference).as_bytes(),
        b"",
        f,
        result.join("\n").as_bytes(),
    );
}
