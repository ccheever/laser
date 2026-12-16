#![allow(dead_code)]
mod k {
    include!("abi/manual.rs");
}
use serde_json::{json, Value};
mod env {
    use std::cell::RefCell;
    thread_local! {pub static VALUE: RefCell<Option<String>>=RefCell::new(None);}
    pub fn var(name: impl AsRef<str>) -> Result<String, ()> {
        assert!(matches!(
            name.as_ref(),
            "EXACT3_FEEDBACK_ENDPOINT" | "EXACT3_FEEDBACK_TOKEN"
        ));
        VALUE.with(|v| v.borrow().clone().ok_or(()))
    }
}
macro_rules! calls {
    () => {
        pub fn case(s: &str) -> Value {
            json!([
                validate_collector_endpoint(s),
                escape_curl_config_value(s),
                confirmed(s),
                diary_url(s, None),
                diary_url(s, Some("entry"))
            ])
        }
        pub fn source(s: Option<&str>) -> Value {
            json!([collector_endpoint(s), ingest_token()])
        }
        pub fn result(ok: bool, s: &[u8]) -> Value {
            json!(http_result(ok, s))
        }
        pub fn check(s: &str) -> Result<(), String> {
            validate_collector_endpoint(s)
        }
        pub fn measured(s: &str) -> usize {
            validate_collector_endpoint(s).map_or_else(|e| e.len(), |_| diary_url(s, None).len())
                + escape_curl_config_value(s).map_or_else(|e| e.len(), |v| v.len())
                + http_result(true, b"{\"id\":\"demo\"}\n201")
                    .unwrap()
                    .1
                    .len()
        }
    };
}
mod old {
    use super::*;
    include!("orig_collect.rs");
    calls!();
}
mod new {
    use super::*;
    include!("ad_collect.rs");
    calls!();
}
fn main() {
    let inputs = [
        "",
        "http",
        "https://",
        "https:///wrong",
        "https://x@y",
        "https://x/@y",
        "https://é:30/path///",
        "https://α",
        "https://x?a",
        "https://x#fragment",
        "https://x\\z",
        "https://x\n",
        "https://x\u{7f}",
        "https://\u{85}",
        "https://\u{9f}",
        "https://\u{a0}",
        "https://\u{3000}",
        "https://a b",
        "HTTPS://a",
        "ftp://a",
        "http://localhost",
        "http://127.0.0.1",
        "http://127.9.255.0:65535/p",
        "http://127.0.0.1:65536",
        "http://127.0.0.1:0",
        "http://127.0.0.1:",
        "http://127.0.0.01",
        "http://127.00.0.1",
        "http://127.0.0.256",
        "http://127.0.0.+1",
        "http://127..0.1",
        "http://127.0.0",
        "http://127.0.0.1.0",
        "http://126.0.0.1",
        "http://[::1]",
        "http://[::1]:01",
        "http://[0:0:0:0:0:0:0:0001]",
        "http://[0:0:0:0:0:0:1]",
        "http://[0:0:0:0:0:0::1]",
        "http://[0:0:0:0:0:0:0::1]",
        "http://[::0.0.0.1]",
        "http://[::]",
        "http://[::2]",
        "http://[::01]",
        "http://[::00001]",
        "http://[::1%3]:88",
        "http://[::1%3]",
        "http://[::1%4294967296]:88",
        "http://[::1%]:88",
        "http://[::1]x",
        "http://[::1",
        "http://[:::1]",
        "http://[::0::1]",
        "http://::1",
        "no",
        "Y",
        "yes",
        " YES\n",
        "yeS\u{3000}",
        "yep",
        "\\\"",
        "X: \t",
        "åβ",
        "line\r\n",
    ];
    if let Some(arg) = std::env::args().nth(1) {
        let f = if arg == "k" {
            new::measured
        } else {
            old::measured
        };
        let mut sum = 0;
        let t = std::time::Instant::now();
        for i in 0..50000 {
            sum += std::hint::black_box(f(inputs[i % inputs.len()]))
        }
        println!("{} {sum}", t.elapsed().as_nanos());
        return;
    }
    for s in inputs {
        let a = old::case(s);
        assert_eq!(a, new::case(s), "{s}");
        println!("{}", json!([0, s, a]));
    }
    for v in [None, Some(""), Some(" \n"), Some(" example ")] {
        env::VALUE.with(|cell| *cell.borrow_mut() = v.map(str::to_owned));
        for s in [None, Some(""), Some("\u{3000}"), Some(" https://explicit ")] {
            let a = old::source(s);
            assert_eq!(a, new::source(s));
            println!("{}", json!([1, s, v, a]));
        }
    }
    for s in [
        b"".as_slice(),
        b"200",
        b"\n204",
        b"x\n\n 429\n",
        b"x\n 500 ",
        b"x\n65535",
        b"x\n65536",
        b"x\n+201",
        b"a\n-2",
        b"a\nb\n204",
        b"\xff\n400",
        b"\xe2\x82",
        b"\xc0\x80",
        b" \t err \n",
        b"bad\nstatus",
        b"\n18446744073709551616",
    ] {
        for ok in [true, false] {
            let a = old::result(ok, s);
            assert_eq!(a, new::result(ok, s));
            println!("{}", json!([2, ok, s, a]));
        }
    }
    for i in 0u32..20000 {
        let v = i.wrapping_mul(2654435761);
        let s = match i % 4 {
            0 => format!(
                "http://127.{}.{}.{}:{}",
                v % 300,
                (v >> 8) % 300,
                (v >> 16) % 300,
                v % 70000
            ),
            1 => format!(
                "http://[{}::{}1]:{}",
                "0:".repeat((v % 8) as usize).trim_end_matches(':'),
                "0:".repeat((v % 5) as usize),
                v % 66000
            ),
            2 => format!("http://[::1%{v}]:{}", v % 67000),
            _ => format!("https://host/{}", char::from_u32(v % 65536).unwrap_or('a')),
        };
        assert_eq!(old::check(&s), new::check(&s), "{s}")
    }
}
