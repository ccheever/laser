// Plan rows are built directly so repeated keys and invalid type indices
// can reach exactly the same API as plans compiled from contracts.
#![allow(dead_code, unused_imports)]
#[path = "adapter/lib.rs"]
mod candidate;
use exact_core_fetch as reference;
use exact_plan::{collection::Paging, *};
use std::fmt::Debug;

fn text(p: &mut Plan, s: &str) -> StrId {
    let i = StrId(p.strings.len().try_into().unwrap());
    p.strings.push(s);
    i
}
fn ty(
    p: &mut Plan,
    kind: TypeKind,
    name: &str,
    elem: Option<TypesId>,
    fields: &[(&str, TypesId)],
) -> TypesId {
    let id = TypesId(p.types.len().try_into().unwrap());
    let start = p.fields.len().try_into().unwrap();
    for &(k, t) in fields {
        let name = text(p, k);
        p.fields.push(FieldsRow { name, ty: t });
    }
    let name = text(p, name);
    p.types.push(TypesRow {
        kind,
        elem,
        name,
        fields: FieldsRange {
            start,
            len: fields.len().try_into().unwrap(),
        },
    });
    id
}
fn plan(mode: &str, pointer: &str) -> Plan {
    let mut p = Plan::default();
    let empty = text(&mut p, "");
    let source = text(&mut p, "api");
    p.sources.push(SourcesRow {
        name: source,
        params: Default::default(),
        ty: TypesId(0),
    });
    let r = FetchesRow {
        source: SourcesId(0),
        method: text(&mut p, "POST"),
        url: text(&mut p, "https://example.com/"),
        origin: empty,
        params: Default::default(),
        headers: Default::default(),
        body: text(&mut p, mode),
        document: text(&mut p, "{ a }"),
        pointer: text(&mut p, pointer),
    };
    p.fetches.push(r);
    p
}
fn param(p: &mut Plan, k: &str, t: TypesId) {
    let name = text(p, k);
    p.fetch_parts.push(FetchPartsRow { name, value: name });
    p.source_params.push(SourceParamsRow { ty: t });
    p.fetches[0].params.len += 1;
    p.sources[0].params.len += 1;
}

#[derive(Default)]
struct Cases {
    total: usize,
    failed: usize,
}
impl Cases {
    fn compare(&mut self, input: impl Debug, expected: impl Debug, actual: impl Debug) {
        self.total += 1;
        if format!("{expected:?}") != format!("{actual:?}") {
            self.failed += 1;
            eprintln!("DIFFERENCE {input:?} Rust {expected:?} K {actual:?}");
        }
    }
    fn request(&mut self, label: &str, p: &Plan, args: &[Value]) {
        let req = |link: exact_core_data::FetchLink| (link.request)(p, &p.fetches[0], args, None).map(|r| (r.method,r.url,r.headers,String::from_utf8(r.body).unwrap()));
        self.compare(label, req(reference::FETCHES), req(candidate::FETCHES));
    }
    fn link(&mut self, p: &Plan, t: TypesId, base: &str, header: &str) {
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
                        first_url: base,
                        current_url: base,
                    },
                )
            };
        }
        self.compare((base, header), result!(reference), result!(candidate));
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
