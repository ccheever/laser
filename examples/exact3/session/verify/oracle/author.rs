use crate::{authored as r, child::Journal, Options};
use exact_core_engine::Compiled;
use serde_json::json;
mod k {
    include!("adapter/authored.rs");
    pub fn actual(m: &str, u: &str, b: &[u8]) -> String {
        issued(m, u, b)
    }
    pub fn expected(input: &str) -> Result<bool, String> {
        let value = json::parse_expected(Some(input))?;
        json::matches_request(
            "GET",
            "/",
            value.as_ref(),
            &[("GET".into(), "/".into(), input.as_bytes().to_vec())],
        )
    }
}
fn reference(m: &str, u: &str, b: &[u8]) -> String {
    format!("{m} {u} {}", String::from_utf8_lossy(b))
        .trim_end()
        .to_string()
}
fn probe(m: &str, u: &str, b: &[u8], emit: bool) {
    let want = reference(m, u, b);
    assert_eq!(k::actual(m, u, b), want);
    if emit {
        println!("{}", json!([m, u, b, want]));
    }
}
pub fn run() {
    let app = std::path::Path::new(env!("RUST_TREE")).join("apps/notes");
    let tests = include_str!(concat!(env!("RUST_TREE"), "/session/verify/tests/cli.rs"));
    let source = tests
        .split("fn an_option_like_edit_replays_as_a_value")
        .nth(1)
        .unwrap()
        .split("r#\"")
        .nth(1)
        .unwrap()
        .split("\"#")
        .next()
        .unwrap();
    let dir = crate::replay::Dir(crate::replay::fresh().unwrap());
    for text in [None, Some("invalid"), Some(source)] {
        if let Some(t) = text {
            std::fs::write(dir.0.join("app.test.contract"), t).unwrap();
        }
        assert_eq!(r::read(&dir.0), k::read(&dir.0));
    }
    let cases = k::read(&dir.0).unwrap();
    let compiled = Compiled::for_verification(&app.join("app.contract")).unwrap();
    let journal = Journal::default();
    for (calls, depth, budget) in [(false, 2, 3), (true, 2, 3), (false, 1, 3), (false, 2, 2)] {
        let opts = Options {
            depth,
            budget,
            ..Options::default()
        };
        let a = r::check(&cases[0], &app, &compiled, &opts, calls, &journal);
        let b = k::check(&cases[0], &app, &compiled, &opts, calls, &journal);
        assert_eq!(a.verdict(), b.verdict());
        assert_eq!(a.detail(), b.detail());
        if !calls && depth == 2 && budget == 3 {
            assert_eq!(a.verdict(), "false", "{a}")
        }
        let mut va = serde_json::to_value(&a).unwrap();
        let mut vb = serde_json::to_value(&b).unwrap();
        fn remove_clock(v: &mut serde_json::Value) {
            if let Some(map) = v.as_object_mut() {
                map.remove("elapsed_ms");
                for v in map.values_mut() {
                    remove_clock(v)
                }
            }
        }
        remove_clock(&mut va);
        remove_clock(&mut vb);
        assert_eq!(va, vb);
    }
    for b in [
        b"".as_slice(),
        b"abc ",
        b"\x00\xff",
        b"ab\xe2\x82",
        b"\xe2\x82@",
        b"\n\r\t",
        "Ώ 🍏\u{2007}".as_bytes(),
    ] {
        probe("POST", "/x", b, true)
    }
    probe("", "", "".as_bytes(), true);
    let mut state = 11u64;
    for i in 0..1_000_000 {
        let mut buf = [0u8; 32];
        for x in &mut buf[..i % 33] {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            *x = (state >> 41) as u8;
        }
        probe("PATCH", "/x", &buf[..i % 33], false);
    }
    for x in [
        "null",
        "123.40",
        "[{},true]",
        "{",
        "{\"x\":1,\"x\":2}",
        "9007199254740993",
    ] {
        let a = exact_session::request_json::parse_expected(Some(x)).and_then(|v| {
            exact_session::request_json::matches_request(
                "GET",
                "/",
                v.as_ref(),
                &[("GET".into(), "/".into(), x.as_bytes().to_vec())],
            )
        });
        assert_eq!(k::expected(x), a);
    }
    eprintln!("authored 4 claims 1000000 bodies");
}
pub fn bench() {
    use std::{hint::black_box, time::Instant};
    let body = b"{\"title\":\"new\"}";
    eprintln!(
        "authored output_capacity_rust={} output_capacity_k={} schedule_bytes=40",
        reference("PATCH", "/1", body).capacity(),
        k::actual("PATCH", "/1", body).capacity()
    );
    let measure = |laser: bool| {
        let start = Instant::now();
        for _ in 0..32768 {
            black_box(if laser {
                k::actual("PATCH", "/1", black_box(body))
            } else {
                reference("PATCH", "/1", black_box(body))
            });
        }
        start.elapsed().as_nanos()
    };
    black_box((measure(true), measure(false)));
    for i in 0..21 {
        let a = measure(i % 2 == 1);
        let b = measure(i % 2 == 0);
        let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
        println!("authored {r} {k} {}", measure(false));
    }
}
