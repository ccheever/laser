// Both implementations see the same Plan, Value and Plan row objects.
// Only the unmodified crate supplies expected results.
#![allow(dead_code)]
#[path = "adapter/lib.rs"]
mod candidate;
use exact_core_data::{Failure, HttpRequest};
use exact_core_fetch as reference;
use exact_plan::{collection::Paging, Plan, Value};
use std::fmt::Debug;

fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            (x.is_nan() && y.is_nan()) || x.to_bits() == y.to_bits()
        }
        (Value::Option(Some(x)), Value::Option(Some(y))) => same(x, y),
        (Value::Record(x), Value::Record(y)) | (Value::List(x), Value::List(y)) => {
            x.len() == y.len() && x.iter().zip(y.iter()).all(|(v, w)| same(v, w))
        }
        _ => a == b,
    }
}
fn values(a: &Option<Value>, b: &Option<Value>) -> bool {
    match (a, b) {
        (Some(x), Some(y)) => same(x, y),
        _ => a.is_none() && b.is_none(),
    }
}
fn answer(a: &Result<Value, Failure>, b: &Result<Value, Failure>) -> bool {
    match (a, b) {
        (Ok(x), Ok(y)) => same(x, y),
        (Err(x), Err(y)) => format!("{x:?}") == format!("{y:?}"),
        _ => false,
    }
}
fn request(a: &Result<HttpRequest, Failure>, b: &Result<HttpRequest, Failure>) -> bool {
    match (a, b) {
        (Ok(x), Ok(y)) => x == y,
        (Err(x), Err(y)) => format!("{x:?}") == format!("{y:?}"),
        _ => false,
    }
}
fn observed<A: Debug, B: Debug>(a: &A, b: &B) -> bool {
    format!("{a:?}") == format!("{b:?}")
}
fn ask(_: &Plan, _: u32) -> bool {
    true
}

// The entry being checked, for corrupting K's output in the trace build.
#[cfg(fetch_trace)]
static CURRENT: std::sync::Mutex<&'static str> = std::sync::Mutex::new("");
#[cfg(fetch_trace)]
pub fn corrupting() -> bool {
    std::env::var("CORRUPT_ENTRY").map_or(false, |e| e == *CURRENT.lock().unwrap())
}

#[cfg(fetch_trace)]
fn check_widths() {
    use candidate::wire::{end, Wire};
    let max = u32::MAX as usize;
    assert_eq!(end(1, max - 1).unwrap(), max);
    assert!(end(1, max).is_err());
    assert!(end(usize::MAX, 1).is_err());
    let mut w = Wire::new();
    assert!(w.reserve(max).is_err());
    assert_eq!(w.w.len(), 16);
    assert!(w.reserve(0).is_ok());
}

fn main() {
    #[cfg(fetch_trace)]
    check_widths();
    let count: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let dir = std::path::Path::new(env!("FETCH_OUT"));
    let read = |name| Plan::decode(&std::fs::read(dir.join(name)).unwrap()).unwrap();
    let p = read("rows");
    let load = read("load");
    let row = &p.fetches[0];
    let ty = p.sources[row.source.0 as usize].ty;
    let h = Value::record(vec![Value::list(vec![]), Value::Number(1.)]);
    let paths = vec!["/id".into(), "/title".into()];
    let link = Paging::new(50, None);
    let cursor = Paging::new(50, Some(("/after".into(), "cursor".into())));
    let first = "https://example.com/items";
    let reported = reference::with_pages(reference::FAILURE_RECORDS);
    let actual = candidate::with_pages(candidate::FAILURE_RECORDS);
    let mut seed = 0x9e3779b9_u32;
    let mut data = Vec::new();
    for i in 0..count {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = seed;
        let y = seed.rotate_left(11);
        let z = seed.rotate_left(23);
        let text = [
            "alpha",
            "",
            r#"a\nb"#,
            r#"a\"b"#,
            "Ω",
            r#"\u0000"#,
            r#"\uD834\uDD1E"#,
            "a /?&%",
        ][((x >> 12) & 7) as usize];
        let number = match y % 8 {
            0 => format!("-{x}.{}", z % 10000),
            1 => format!("{x}e-{}", z % 22),
            2 => "-0".into(),
            _ => x.to_string(),
        };
        let item = format!(r#"{{"id":{number},"title":"{text}"}}"#);
        let token = match z % 11 {
            _ if i % 16384 == 1 || i % 16384 == 2 => {
                format!("\"{}\"", "a".repeat(4095 + (i % 16384) as usize))
            }
            0 => "null".into(),
            1 => "true".into(),
            2 => "\"\"".into(),
            _ => format!("\"{text}{y}\""),
        };
        let suffix = match x % 13 {
            0 => format!(",{item}"),
            1 => format!(",{{\"title\":\"{y}\"}}"),
            2 => ",null".into(),
            _ => String::new(),
        };
        let rows = if y % 17 == 0 {
            String::new()
        } else {
            format!("{item}{suffix}")
        };
        let depth = match i % 16384 {
            3 => 126,
            4 => 127,
            _ => (z % 6) as usize,
        };
        let prefix = "[".repeat(depth);
        let end = "]".repeat(depth);
        data.clear();
        let body =
            format!("{{\n\"ignored\":{prefix}{x}{end},\"items\":[{rows}],\"after\":{token}}}");
        data.extend(body.as_bytes());
        if i != 0 && i % 128 == 0 {
            data[1] = (i / 128) as u8;
        } else if i != 0 && i % 113 == 0 {
            data.truncate(y as usize % data.len());
        } else if i != 0 && i % 127 == 0 {
            data.extend(b"!");
        }
        let bytes = data.as_slice();
        macro_rules! check {
            ($name:literal,$condition:expr,$input:expr) => {
                #[cfg(fetch_trace)]
                {
                    *CURRENT.lock().unwrap() = $name;
                }
                let same = $condition;
                #[cfg(fetch_trace)]
                {
                    *CURRENT.lock().unwrap() = "";
                }
                if !same {
                    eprintln!(
                        "DIFFERENCE {} row {} seed {} input {:?}",
                        $name, i, x, $input
                    );
                    std::process::exit(2)
                }
                #[cfg(fetch_trace)]
                eprintln!("checked {}", $name);
            };
        }
        check!(
            "decode",
            {
                let a = reference::decode(&p, row, ty, bytes, None);
                let b = candidate::decode(&p, row, ty, bytes, None);
                values(&a.0, &b.0) && observed(&a.1, &b.1)
            },
            bytes
        );
        check!(
            "reply",
            values(
                &(reference::FETCHES.reply)(&p, row, ty, bytes, None),
                &(candidate::FETCHES.reply)(&p, row, ty, bytes, None)
            ),
            bytes
        );
        check!(
            "bound",
            observed(
                &reference::decode_bound(&p, row, ty, bytes),
                &candidate::decode_bound(&p, row, ty, bytes)
            ),
            bytes
        );
        check!(
            "flat",
            observed(
                &reference::decode_bound_flat(&p, row, ty, bytes),
                &candidate::decode_bound_flat(&p, row, ty, bytes)
            ),
            bytes
        );
        check!(
            "mapped",
            observed(
                &reference::decode_bound_mapped(&p, row, ty, &paths, bytes),
                &candidate::decode_bound_mapped(&p, row, ty, &paths, bytes)
            ),
            bytes
        );
        check!(
            "listed",
            values(
                &reference::listed(&p, row, ty, bytes, Some(&h), ask),
                &candidate::listed(&p, row, ty, bytes, Some(&h), ask)
            ),
            bytes
        );
        let budget = if y % 9 == 0 { (0, 0) } else { (100, 65536) };
        check!(
            "page",
            answer(
                &reported.page.unwrap()(&p, row, ty, bytes, budget),
                &actual.page.unwrap()(&p, row, ty, bytes, budget)
            ),
            bytes
        );
        let failure_body = if i == 0 { b"{}".as_slice() } else { bytes };
        check!(
            "failure",
            observed(
                &reported.failure.unwrap()(&p, row, ty, failure_body),
                &actual.failure.unwrap()(&p, row, ty, failure_body)
            ),
            failure_body
        );
        let key = if x % 7 == 0 { "X-Unrelated" } else { "LiNk" };
        let rel = match y % 7 {
            0 => "prev",
            1 => "\"prev next\"",
            2 => "\"next prev\"",
            _ => "next",
        };
        let target = match z % 8 {
            0 => format!("//host{x}.test/x"),
            1 => format!("?q={y}&a=%20"),
            2 => format!("/item/{y}#a"),
            3 => format!("https://example.com:443/a/{y}"),
            4 => format!("../x/{y}"),
            5 => format!("x%{y:02x}"),
            6 => format!("/a/{y}/%2E%2e/x"),
            _ => format!("item?c={x}"),
        };
        let header = match i % 47 {
            0 => format!(r#"<{target}>; rel=next; anchor=" https:items ""#),
            1 => format!(r#"<{target}>; rel=next; anchor="//example.com:/items""#),
            2 => format!("<custom://host:{port}/{x}>; rel=next", port = y % 70000),
            3 => format!("<ftp://example.com:21/{x}>; rel=next"),
            4 => format!("<ws://[::1]:80/{x}>; rel=next"),
            5 => format!("<custom://host:xx/{x}>; rel=next"),
            6 => format!("<custom://[::1]/{x}>; rel=next"),
            7 => format!("<custom://[:::]/{x}>; rel=next"),
            8 => format!("<file://host:1/{x}>; rel=next"),
            _ => format!("<{target}>; rel={rel}"),
        };
        let headers = [(key.into(), header)];
        let a = || reference::PageReply {
            body: bytes,
            headers: &headers,
            first_url: first,
            current_url: first,
        };
        let b = || candidate::PageReply {
            body: bytes,
            headers: &headers,
            first_url: first,
            current_url: first,
        };
        check!(
            "paged",
            observed(
                &reference::decode_bound_paged(&p, row, ty, &paths, &cursor, a()),
                &candidate::decode_bound_paged(&p, row, ty, &paths, &cursor, b())
            ),
            (bytes, &headers)
        );
        check!(
            "spelled",
            observed(
                &reference::decode_bound_paged_spelled(&p, row, ty, &link, a()),
                &candidate::decode_bound_paged_spelled(&p, row, ty, &link, b())
            ),
            (bytes, &headers)
        );
        let host = match x % 9 {
            0 => "bücher.test",
            1 => "127.1",
            2 => "[::1]",
            3 => "a..b",
            4 => "u@host",
            5 => "xn--",
            _ => "ExAmPle.com",
        };
        let port = if i == 0 { 443 } else { z % 70000 };
        let url = match i % 16384 {
            5 => format!("https://a/{}\\{x}", "x".repeat(16384)),
            6 => format!("https://%61{}.test/{x}", "z".repeat(8192)),
            7 => format!("https://{}é.test/{x}", "z".repeat(999)),
            8 => format!("https://{}é.test/{x}", "z".repeat(1000)),
            9 => format!("https://x\u{ad}n--.test/{x}"),
            10 => format!("https://x\u{ad}n--bcher-kva.test/{x}"),
            _ => format!("https://{host}:{port}/x/{x}/../{y}?q={text}"),
        };
        check!(
            "normalize",
            reference::normalized_request_url(&url) == candidate::normalized_request_url(&url),
            &url
        );
        let arg = format!("{x}/{text}{}", if z % 7 == 0 { "\n" } else { "" });
        let args = [Value::str(&arg)];
        let req =
            |link: exact_core_data::FetchLink| (link.request)(&load, &load.fetches[0], &args, None);
        check!(
            "request",
            request(&req(reference::FETCHES), &req(candidate::FETCHES)),
            &arg
        );
    }
    println!("{count}");
}
