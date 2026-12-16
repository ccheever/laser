// Every input the audits reported, against unmodified Rust.
#![allow(dead_code, unused_imports)]
#[path = "adapter/lib.rs"]
mod candidate;
use exact_core_fetch as reference;
use exact_plan::{collection::Paging, *};
use std::fmt::Debug;
#[path = "plans.rs"]
mod plans;
use plans::*;

#[derive(Default)]
struct Cases {
    total: usize,
    failed: usize,
}
impl Cases {
    fn compare(&mut self, input: impl Debug, expected: impl Debug, actual: impl Debug) {
        self.total += 1;
        if std::env::var_os("SHOW").is_some() {
            eprintln!("{input:?} {expected:?}");
        }
        if format!("{expected:?}") != format!("{actual:?}") {
            self.failed += 1;
            eprintln!("DIFFERENCE {input:?} Rust {expected:?} K {actual:?}");
        }
    }
    fn request(&mut self, label: &str, p: &Plan, args: &[Value]) {
        let req = |link: exact_core_data::FetchLink| (link.request)(p, &p.fetches[0], args, None).map(|r| (r.method,r.url,r.headers,String::from_utf8(r.body).unwrap()));
        self.compare(label, req(reference::FETCHES), req(candidate::FETCHES));
        if std::env::var_os("TIME").is_some() {
            // Median of nine calls per side, alternating.
            let mut times = [Vec::new(), Vec::new()];
            for _ in 0..9 {
                for (side, link) in [reference::FETCHES, candidate::FETCHES].into_iter().enumerate() {
                    let start = std::time::Instant::now();
                    std::hint::black_box(req(link)).ok();
                    times[side].push(start.elapsed().as_secs_f64() * 1e3);
                }
            }
            for t in &mut times {
                t.sort_by(f64::total_cmp)
            }
            eprintln!("TIME {label} Rust {:.3} ms K {:.3} ms", times[0][4], times[1][4]);
        }
    }
    fn link(&mut self, p: &Plan, t: TypesId, base: &str, header: &str) {
        self.link_from(p, t, base, base, header)
    }
    fn link_from(&mut self, p: &Plan, t: TypesId, first: &str, base: &str, header: &str) {
        let paging = Paging::new(50, None);
        let headers = [("Link".to_owned(), header.to_owned())];
        macro_rules! result {
            ($m:ident) => {
                $m::decode_bound_paged_spelled(
                    p,
                    &p.fetches[0],
                    t,
                    &paging,
                    $m::PageReply {
                        body: br#"{"data":[{"id":1}]}"#,
                        headers: &headers,
                        first_url: first,
                        current_url: base,
                    },
                )
            };
        }
        self.compare((first, base, header), result!(reference), result!(candidate));
    }
}
fn main() {
    let mut c = Cases::default();
    let mut p = plan("graphql", "/0");
    let n = ty(&mut p, TypeKind::Number, "number", None, &[]);
    let s = ty(&mut p, TypeKind::String, "string", None, &[]);
    let boolean = ty(&mut p, TypeKind::Bool, "bool", None, &[]);
    let status = ty(
        &mut p,
        TypeKind::String,
        "status",
        None,
        &[("ok", s), ("bad", s)],
    );
    let option = ty(&mut p, TypeKind::Option, "optional", Some(n), &[]);
    let rec = ty(
        &mut p,
        TypeKind::Record,
        "Item",
        None,
        &[("a", n), ("b", option)],
    );
    let list = ty(&mut p, TypeKind::List, "Item[]", Some(rec), &[]);
    for (t, body) in [
        (s, r#"["ok"]"#),
        (n, "[1]"),
        (boolean, "[false]"),
        (status, r#"["ok"]"#),
        (list, "[[]]"),
        (n, r#"{"0":1}"#),
    ] {
        let r = &p.fetches[0];
        let b = body.as_bytes();
        c.compare(
            ("F1 decode", t, body),
            reference::decode(&p, r, t, b, None),
            candidate::decode(&p, r, t, b, None),
        );
        c.compare(
            ("F1 flat", t, body),
            reference::decode_bound_flat(&p, r, t, b),
            candidate::decode_bound_flat(&p, r, t, b),
        );
        let page =
            |link: exact_core_data::FetchLink| link.page.unwrap()(&p, r, t, b, (1024, 65536));
        c.compare(
            ("F1 page", t, body),
            page(reference::with_pages(reference::FAILURE_RECORDS)),
            page(candidate::with_pages(candidate::FAILURE_RECORDS)),
        );
    }
    for body in ["json", "graphql"] {
        for nested in [false, true] {
            for duplicate in [false, true] {
                let mut p = plan(body, "");
                let s = ty(&mut p, TypeKind::String, "string", None, &[]);
                let n = ty(&mut p, TypeKind::Number, "number", None, &[]);
                let fields = if duplicate {
                    [("a", s), ("a", s)]
                } else {
                    [("z", n), ("a", s)]
                };
                let mut args = if duplicate {
                    vec![Value::str("first"), Value::str("second")]
                } else {
                    vec![Value::Number(f64::NAN), Value::Number(1.)]
                };
                if nested {
                    let t = ty(&mut p, TypeKind::Record, "Item", None, &fields);
                    param(&mut p, "p", t);
                    args = vec![Value::record(args)];
                } else {
                    for (k, t) in fields {
                        param(&mut p, k, t)
                    }
                }
                c.request(
                    &format!("F2 {body} nested={nested} duplicate={duplicate}"),
                    &p,
                    &args,
                );
            }
        }
        let mut p = plan(body, "");
        let cycle = ty(&mut p, TypeKind::List, "cycle", Some(TypesId(0)), &[]);
        let s = ty(&mut p, TypeKind::String, "string", None, &[]);
        param(&mut p, "z", cycle);
        param(&mut p, "a", s);
        c.request("F2 cyclic", &p, &[Value::Unit, Value::Number(1.)]);
    }
    // Rust refuses a shape that nests deeper than 64: both sides of it.
    for depth in 61..=67 {
        for body in ["json", "graphql"] {
            let mut p = plan(body, "");
            let mut t = ty(&mut p, TypeKind::Number, "number", None, &[]);
            let mut v = Value::Number(1.);
            for level in 0..depth {
                if level % 3 == 2 {
                    t = ty(&mut p, TypeKind::Record, "Item", None, &[("x", t)]);
                    v = Value::record(vec![v]);
                } else if level % 3 == 1 {
                    t = ty(&mut p, TypeKind::Option, "optional", Some(t), &[]);
                    v = Value::some(v);
                } else {
                    t = ty(&mut p, TypeKind::List, "list", Some(t), &[]);
                    v = Value::list(vec![v]);
                }
            }
            param(&mut p, "deep", t);
            c.request(&format!("depth {depth} {body}"), &p, &[v]);
            let row = &p.fetches[0];
            c.compare(
                ("depth failure", depth, body),
                reference::FAILURE_RECORDS.failure.unwrap()(&p, row, t, b"[]"),
                candidate::FAILURE_RECORDS.failure.unwrap()(&p, row, t, b"[]"),
            );
        }
    }
    for count in [200, 500, 1000, 2000] {
        let mut p = plan("json", "");
        let n = ty(&mut p, TypeKind::Number, "number", None, &[]);
        for i in (0..count).rev() {
            param(&mut p, &format!("key{i:05}"), n)
        }
        c.request(
            &format!("F6 reverse {count}"),
            &p,
            &vec![Value::Number(1.); count],
        );
    }
    // A long string that every escape form lengthens: controls, quotes, UTF-8.
    for repeat in [1, 1000, 400_000] {
        let mut p = plan("json", "");
        let s = ty(&mut p, TypeKind::String, "string", None, &[]);
        param(&mut p, "x", s);
        let arg = "\u{1}é\"".repeat(repeat);
        c.request(&format!("P1 string {}", arg.len()), &p, &[Value::str(&arg)]);
    }
    let mut p = plan("", "");
    let s = ty(&mut p, TypeKind::String, "string", None, &[]);
    param(&mut p, "x", s);
    let name = text(&mut p, "X-A");
    let value = text(&mut p, "v{x}");
    p.fetch_parts.push(FetchPartsRow { name, value });
    p.fetches[0].headers = FetchPartsRange { start: 1, len: 1 };
    for arg in ["a\0b", "a\rb", "a\nb", "a\tb", "ab"] {
        c.request("M-a", &p, &[Value::str(arg)])
    }
    let mut p = plan("", "/data");
    let n = ty(&mut p, TypeKind::Number, "number", None, &[]);
    let row = ty(&mut p, TypeKind::Record, "Item", None, &[("id", n)]);
    let list = ty(&mut p, TypeKind::List, "Item[]", Some(row), &[]);
    let base = "https://example.com/a/b";
    for target in ["1abc://example.com/a", "a_b://example.com/x", "/C:/../x"] {
        c.link(&p, list, base, &format!("<{target}>; rel=next"));
    }
    for anchor in [
        "1:b",
        "a_b:c",
        "https://@example.com/a/b",
        "https://:@example.com/a/b",
        "//@example.com/a/b",
        "https:///example.com/a/b",
        "https:////example.com/a/b",
    ] {
        let current = if anchor == "1:b" || anchor == "a_b:c" {
            format!("https://example.com/a/{anchor}")
        } else {
            base.into()
        };
        c.link(
            &p,
            list,
            &current,
            &format!(r#"<https://example.com/next>; rel=next; anchor="{anchor}""#),
        );
    }
    c.link(
        &p,
        list,
        "https://example.com/a/1:b",
        r#"<//>; rel=next; anchor="1:b""#,
    );
    // Equal-length origins, a valueless parameter before a comma, a missing
    // comma and an invalid first URL.
    for (first, header) in [
        ("https://a.example/", "<https://b.example/n>; rel=next"),
        ("https://a.example/", "<https://a.example/x>; foo,<https://a.example/y>; rel=next"),
        ("https://a.example/", "<https://a.example/x>; rel=next <https://a.example/y>"),
        ("nota", "<https://a.example/x>; rel=next"),
        ("https://é.com/", "</n>; rel=next"),
    ] {
        let current = if first == "nota" { "https://a.example/" } else { first };
        c.link_from(&p, list, first, current, header);
    }
    // Long IDNA hosts: one label of 10,000 é, and 4,000 labels of é.
    let idna = [
        format!("https://{}.com/", "é".repeat(10_000)),
        format!("https://{}com/", "é.".repeat(4_000)),
        format!("https://{}com/", "a.".repeat(40_000)),
    ];
    for url in &idna {
        c.compare(
            ("IDNA", url.len()),
            reference::normalized_request_url(url),
            candidate::normalized_request_url(url),
        );
        if std::env::var_os("TIME").is_some() {
            let mut times = [Vec::new(), Vec::new()];
            for _ in 0..9 {
                let start = std::time::Instant::now();
                std::hint::black_box(reference::normalized_request_url(url));
                times[0].push(start.elapsed().as_secs_f64() * 1e3);
                let start = std::time::Instant::now();
                std::hint::black_box(candidate::normalized_request_url(url));
                times[1].push(start.elapsed().as_secs_f64() * 1e3);
            }
            for t in &mut times {
                t.sort_by(f64::total_cmp)
            }
            eprintln!("TIME IDNA {} Rust {:.3} ms K {:.3} ms", url.len(), times[0][4], times[1][4]);
        }
    }
    let long = format!("https://{}com/", "㍿.".repeat(50));
    for url in [
        "https://\\a\tb",
        "http:127.0.0.1://a'b#é",
        "https://a_b.com:\\a b/a\tb#é",
        &long,
        "https://example.com/C:/../x",
        "https://example.com/a/C:/..",
        "https://example.com/C|/../x",
        "https://example.com/c:/./../x",
        "https://example.com:08080/C:/../C:#é",
        "https://a.b: ",
        "https://a.b:\u{c}",
        " https://1.2.3:\u{c}",
        "\nhttps://a.b.: ",
        "https://a.b:",
    ] {
        c.compare(
            url,
            reference::normalized_request_url(url),
            candidate::normalized_request_url(url),
        )
    }
    for count in [0, 3] {
        let mut p = plan("", "");
        for _ in 0..count {
            ty(&mut p, TypeKind::Number, "number", None, &[]);
        }
        for b in ["1", "!"] {
            let fail = |link: exact_core_data::FetchLink| {
                link.failure.unwrap()(&p, &p.fetches[0], TypesId(99), b.as_bytes())
            };
            c.compare(
                ("F3", count, b),
                fail(reference::FAILURE_RECORDS),
                fail(candidate::FAILURE_RECORDS),
            );
        }
    }
    if c.failed > 0 {
        std::process::exit(2)
    }
    println!("{}", c.total);
}
