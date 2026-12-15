// Grammar-generated inputs against unmodified Rust (R11). Each entry gets
// the count given on the command line; answers and refusals are compared
// in full, and the first difference is printed with its seed and input.
#![allow(dead_code, unused_imports)]
#[path = "adapter/lib.rs"]
mod candidate;
use exact_core_fetch as reference;
use exact_plan::{collection::Paging, *};
use std::fmt::Debug;
#[path = "plans.rs"]
mod plans;
use plans::*;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[self.below(items.len())]
    }
    fn chance(&mut self, n: usize) -> bool {
        self.below(n) == 0
    }
}

const JUNK: &[&str] = &["", "", "", " ", "\t", "\n", "\r", "\x0c", "\x00", " \t", "\x1f"];
const SCHEMES: &[&str] = &[
    "https", "http", "https", "http", "HTTPS", "Http", "ws", "wss", "ftp", "file", "foo", "a+b",
    "1abc", "a_b", "", "ht\ttp", "x-y.z",
];
const SLASHES: &[&str] = &[
    "//", "//", "//", "", "/", "///", "\\", "\\\\", "/\\", "\\/", "\t//", "/\t/", "////",
];
const USERINFO: &[&str] = &[
    "", "", "", "", "@", "u@", ":@", "u:p@", "u:@", ":p@", "a@b@", "a;=[]|@", "é@", "u:p:q@",
    " @", "%40@",
];
const HOSTS: &[&str] = &[
    "example.com",
    "example.com",
    "a.b",
    "a_b.com",
    "EXAMPLE.com",
    "127.0.0.1",
    "1.2.3",
    "0x7f.1",
    "[::1]",
    "[1:2::3]",
    "[::zz]",
    "[::1",
    "bücher.de",
    "\u{337f}.\u{337f}.com",
    "xn--",
    "xn--bcher-kva.de",
    "a..b",
    "",
    "a b",
    "a%41",
    "%zz",
    "faß.de",
    "\u{ad}",
    "a.b.",
    "1.2.3.4.5",
    "999999999999",
    "a\tb",
    "a\\b",
    "a<b",
    "１２７。０。０。１",
    "a-b--c",
    "C:",
    "c|",
];
const PORTS: &[&str] = &[
    "", "", "", "", ":", ":0", ":80", ":443", ":08080", ":65535", ":65536", ":x", ": ", ":\t1",
    ":1:2", ":\x0c",
];
const SEGMENTS: &[&str] = &[
    "a", "b", "..", ".", "%2e", "%2E%2e", ".%2e", "%2e.", "C:", "c|", "CC:", "C:x", "1:", "a b",
    "é", "{}", "^`", "%", "%41", "\t", "\x7f", "'", "\"<>", "", "a:b", "a@b", "\x00", "...",
];
const QUERIES: &[&str] = &[
    "", "", "", "?", "?a=b", "?'`\"<>", "?é", "?a\\b", "?\x00", "?a?b", "? ",
];
const FRAGMENTS: &[&str] = &["", "", "", "#", "#é", "#`'<>", "#a#b", "#\x00", "#\\", "# x"];

// Each part is a valid spelling most of the time and an edge otherwise.
fn part<'a>(r: &mut Rng, good: &'a str, edges: &[&'a str], odds: usize) -> &'a str {
    if r.below(odds) == 0 { r.pick(edges) } else { good }
}

fn url(r: &mut Rng) -> String {
    let mut s = String::new();
    s += part(r, "", JUNK, 6);
    let good = if r.chance(2) { "https" } else { "http" };
    let scheme = part(r, good, SCHEMES, 4);
    if !scheme.is_empty() || r.chance(2) {
        s += scheme;
        s += ":";
    }
    s += part(r, "//", SLASHES, 4);
    s += part(r, "", USERINFO, 6);
    s += part(r, "example.com", HOSTS, 2);
    if r.chance(12) {
        s += r.pick(HOSTS);
    }
    s += part(r, "", PORTS, 4);
    if r.chance(10) {
        s += r.pick(&["://", "\\", "/:", "@"]);
        s += r.pick(HOSTS);
    }
    for _ in 0..r.below(5) {
        s += part(r, "/", &["\\", "//", "/\t"], 5);
        s += part(r, "seg", SEGMENTS, 2);
    }
    s += part(r, "", QUERIES, 3);
    s += part(r, "", FRAGMENTS, 4);
    s += part(r, "", JUNK, 6);
    s
}

// References are what a Link header can carry: graphic ASCII, mostly.
fn reference_text(r: &mut Rng) -> String {
    let mut s = match r.below(8) {
        0 => {
            let mut s = String::from(part(r, "https:", &["http:", "ws:", "ftp:", "file:", "foo:", "1abc:", "a_b:", "HTTPS:", "https:"], 2));
            s += part(r, "//", &["", "/", "///"], 4);
            s += part(r, "example.com", &["other.test", "example.com:443", "example.com:8443", "a:", "[::1]", "", "x@y", "a:b", "a]", "EXAMPLE.com.", "example.com:0443"], 2);
            s
        }
        1 => String::from(r.pick(&["//example.com", "//other.test", "//a@b", "//", "///x", "//example.com:", "//Example.com:443"])),
        _ => String::new(),
    };
    for _ in 0..1 + r.below(3) {
        s += part(r, "/", &["", "?", "#", "%", "%2", "%41"], 3);
        s += part(r, "p", &["a", "..", ".", "C:", "c|", "1:b", "a_b://x", "%2e", "p=2", "x:y", "", "*", "~", "é", " ", "<", "\\", "items?p=2"], 2);
    }
    s
}

fn anchor_text(r: &mut Rng) -> String {
    match r.below(4) {
        0 => url(r),
        1 => reference_text(r),
        _ => {
            let mut s = String::from(r.pick(&["", " ", "\t", "https:", "HTTPS:", "http:", "//", "https://", "https:///", "https://@", "https://:@", "//@"]));
            s += r.pick(&["", "example.com", "example.com/", "1:b", "a_b:c", "a/1:b", "a/b"]);
            s += r.pick(&["", "/a/b", "/a/1:b", "a/b", "/a/C:/..", "?q", "#f", " ", "\t", "\\a\\b"]);
            s
        }
    }
}

fn quoted(s: &str) -> String {
    let mut q = String::from("\"");
    for c in s.chars() {
        if c == '"' || c == '\\' {
            q.push('\\');
        }
        q.push(c);
    }
    q.push('"');
    q
}

fn link_header(r: &mut Rng) -> String {
    let mut h = String::new();
    for i in 0..1 + r.below(3) {
        if i > 0 {
            h += r.pick(&[",", ", ", " ,", ",,", ""]);
        }
        h += r.pick(&["", " ", "\t"]);
        h += "<";
        h += &reference_text(r);
        h += part(r, ">", &["", " "], 20);
        if r.chance(2) {
            h += "; rel=next";
        }
        for _ in 0..r.below(3) {
            h += r.pick(&[";", "; ", " ;", ";\t"]);
            h += &match r.below(7) {
                0 | 1 => format!("rel={}", r.pick(&["next", "NEXT", "\"next\"", "\"prev next\"", "prev", "\"\"", "", "\"next\tprev\"", "\"next\x0cprev\""])),
                2 | 3 => format!("anchor={}", quoted(&anchor_text(r))),
                4 => format!("anchor={}", r.pick(&["x", "1:b", "", "a/b"])),
                5 => String::from(r.pick(&["title=x", "flag", "x=\"\\\"\"", "=x", "rel", "anchor"])),
                _ => format!("Rel = {}", r.pick(&["next", "\"next\""])),
            };
        }
        h += part(r, "", &[" ", "x", "\t"], 10);
    }
    h
}

fn current(r: &mut Rng) -> String {
    match r.below(5) {
        0 => url(r),
        _ => String::from(r.pick(&[
            "https://example.com/a/b",
            "https://example.com/a/1:b",
            "https://example.com/a/a_b:c",
            "https://example.com/C:/b?q",
            "https://example.com:8443/a/",
            "HTTPS://Example.COM/a/b#f",
            "http://example.com/",
            "https://[::1]/a",
        ])),
    }
}

// A reply type for the paged selection.
fn page_plan() -> (Plan, TypesId) {
    let mut p = plan("", "/data");
    let n = ty(&mut p, TypeKind::Number, "number", None, &[]);
    let row = ty(&mut p, TypeKind::Record, "Item", None, &[("id", n)]);
    let list = ty(&mut p, TypeKind::List, "Item[]", Some(row), &[]);
    (p, list)
}

const NAMES: &[&str] = &["a", "b", "z", "a", "aa", "B", "", "é", "a\"b", "ab", "b"];

fn shape(r: &mut Rng, p: &mut Plan, depth: usize) -> TypesId {
    let pick = if depth > 3 { r.below(4) } else if r.chance(30) { 8 } else { r.below(8) };
    match pick {
        0 => ty(p, TypeKind::Number, "number", None, &[]),
        1 => ty(p, TypeKind::String, "string", None, &[]),
        2 => ty(p, TypeKind::Bool, "bool", None, &[]),
        3 => ty(p, TypeKind::Unit, "unit", None, &[]),
        4 | 5 => {
            let inner = shape(r, p, depth + 1);
            ty(p, TypeKind::Option, "optional", Some(inner), &[])
        }
        6 => {
            let inner = shape(r, p, depth + 1);
            ty(p, TypeKind::List, "list", Some(inner), &[])
        }
        7 => {
            let count = r.below(4);
            let mut fields = Vec::new();
            for _ in 0..count {
                let t = shape(r, p, depth + 1);
                fields.push((r.pick(NAMES), t));
            }
            ty(p, TypeKind::Record, "Item", None, &fields)
        }
        _ => {
            // A row whose element refers back to itself nests without end.
            let id = TypesId(p.types.len() as u32);
            ty(p, TypeKind::List, "cycle", Some(id), &[])
        }
    }
}

// A value that usually fits the shape and sometimes does not.
fn value(r: &mut Rng, p: &Plan, t: TypesId, depth: usize) -> Value {
    let row = &p.types[t.0 as usize];
    if r.chance(40) || depth > 6 {
        return match r.below(6) {
            0 => Value::Number(f64::NAN),
            1 => Value::Number(f64::INFINITY),
            2 => Value::str("x"),
            3 => Value::Unit,
            4 => Value::record(vec![]),
            _ => Value::NONE,
        };
    }
    match row.kind {
        TypeKind::Number => Value::Number(
            [0.0, -0.0, 1.5, 1e21, 5e-324, -7.0, 0.1 + 0.2, 1e300 * 10.0, f64::NAN, 2.0, 3.0, 1e-7][{ let n = if r.chance(10) { 12 } else { 7 }; r.below(n) }],
        ),
        TypeKind::String => Value::str(r.pick(&["", "a", "é", "\"\\\n", "\u{0}", "\u{2028}"])),
        TypeKind::Bool => Value::Bool(r.chance(2)),
        TypeKind::Unit => Value::Unit,
        TypeKind::Option => {
            if r.chance(3) {
                Value::NONE
            } else {
                Value::some(value(r, p, row.elem.unwrap(), depth + 1))
            }
        }
        TypeKind::List => {
            let n = r.below(3);
            Value::list((0..n).map(|_| value(r, p, row.elem.unwrap(), depth + 1)).collect())
        }
        TypeKind::Record => {
            let mut items: Vec<_> = row
                .fields
                .iter()
                .map(|f| value(r, p, p.field(f).ty, depth + 1))
                .collect();
            if r.chance(30) {
                items.push(Value::Unit);
            }
            Value::record(items)
        }
        _ => Value::Unit,
    }
}

fn request_case(r: &mut Rng) -> (Plan, Vec<Value>) {
    let body = r.pick(&["json", "graphql", "json", ""]);
    let mut p = plan(body, "");
    let url = part(r, "https://example.com/", &["https://example.com/{a}", "https://example.com/{b}?{z}", "https://example.com/{"], 4);
    p.fetches[0].url = text(&mut p, url);
    let count = r.below(6);
    let mut types = Vec::new();
    for _ in 0..count {
        types.push(shape(r, &mut p, 0));
    }
    for t in &types {
        let name = r.pick(NAMES);
        param(&mut p, name, *t);
    }
    if r.chance(3) {
        let name = text(&mut p, r.pick(&["X-A", "Accept", "content-type"]));
        let value = text(&mut p, r.pick(&["v{a}", "{b}", "x", "{secret:k}"]));
        let start = p.fetch_parts.len() as u32;
        p.fetch_parts.push(FetchPartsRow { name, value });
        p.fetches[0].headers = FetchPartsRange { start, len: 1 };
    }
    let mut args: Vec<_> = types.iter().map(|t| value(r, &p, *t, 0)).collect();
    if r.chance(8) {
        args.pop();
    }
    (p, args)
}

// JSON replies whose root is any kind, with or without an errors member.
// Half of them put a value of the reply type at the pointer.
fn reply(r: &mut Rng, pointer: &str, kind: usize) -> String {
    let good = ["1", "\"ok\"", "false", "\"ok\"", "[{\"a\":1,\"b\":null}]", "[1,2]"][kind];
    let scalar = |r: &mut Rng| String::from(r.pick(&["1", "\"ok\"", "\"bad\"", "false", "null", "-0", "[]", "{}", good]));
    let errors = |r: &mut Rng| String::from(r.pick(&["[]", "[]", "[{}]", "[{\"message\":\"m\"}]", "null", "{}", "[1]"]));
    if r.chance(2) {
        let mut v = String::from(good);
        for token in pointer.rsplit('/').filter(|t| !t.is_empty()) {
            v = if token.chars().all(|c| c.is_ascii_digit()) {
                let n: usize = token.parse().unwrap();
                format!("[{}{v}]", "0,".repeat(n))
            } else {
                format!("{{\"{token}\":{v}}}")
            };
        }
        if r.chance(2) && v.starts_with('{') {
            v = format!("{{\"errors\":{},{}", errors(r), &v[1..]);
        }
        return v;
    }
    let inner = |r: &mut Rng| match r.below(4) {
        0 => scalar(r),
        1 => format!("[{}]", scalar(r)),
        2 => format!("{{\"a\":{}}}", scalar(r)),
        _ => format!("[{{\"a\":{},\"b\":{}}}]", scalar(r), scalar(r)),
    };
    match r.below(6) {
        0 => scalar(r),
        1 => format!("[{}]", inner(r)),
        2 => format!("[{},{}]", inner(r), inner(r)),
        3 => format!("{{\"errors\":{},\"data\":{}}}", errors(r), inner(r)),
        4 => format!("{{\"data\":{},\"errors\":{}}}", inner(r), errors(r)),
        _ => format!("{{\"0\":{},\"a\":{},\"data\":{{\"a\":{}}}}}", inner(r), inner(r), inner(r)),
    }
}

fn graphql_case(r: &mut Rng) -> (Plan, TypesId, usize, &'static str) {
    let body = r.pick(&["graphql", "graphql", "json"]);
    let pointer = r.pick(&["", "/0", "/a", "/errors", "/data", "/data/a", "/0/a", "/1"]);
    let mut p = plan(body, pointer);
    let kind = r.below(6);
    let t = match kind {
        0 => ty(&mut p, TypeKind::Number, "number", None, &[]),
        1 => ty(&mut p, TypeKind::String, "string", None, &[]),
        2 => ty(&mut p, TypeKind::Bool, "bool", None, &[]),
        3 => {
            let s = ty(&mut p, TypeKind::String, "string", None, &[]);
            ty(&mut p, TypeKind::String, "status", None, &[("ok", s), ("bad", s)])
        }
        4 => {
            let n = ty(&mut p, TypeKind::Number, "number", None, &[]);
            let o = ty(&mut p, TypeKind::Option, "optional", Some(n), &[]);
            let rec = ty(&mut p, TypeKind::Record, "Item", None, &[("a", n), ("b", o)]);
            ty(&mut p, TypeKind::List, "Item[]", Some(rec), &[])
        }
        _ => {
            let n = ty(&mut p, TypeKind::Number, "number", None, &[]);
            ty(&mut p, TypeKind::List, "number[]", Some(n), &[])
        }
    };
    (p, t, kind, pointer)
}

// The input under comparison, printed if either side panics or traps.
static CURRENT: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
fn current_input(name: &str, i: usize, input: impl Debug) {
    *CURRENT.lock().unwrap() = format!("{name} row {i} input {input:?}");
}

fn differ(name: &str, i: usize, input: impl Debug, rust: impl Debug, k: impl Debug) -> ! {
    eprintln!("DIFFERENCE {name} row {i} input {input:?}\nRust {rust:?}\nK    {k:?}");
    std::process::exit(2)
}

fn main() {
    let count: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    // Outcome classes per entry, printed to stderr so a run shows its reach.
    let mut seen = std::collections::BTreeMap::<String, usize>::new();
    let mut class = |name: &str, answer: &str| {
        let head: String = answer.chars().take_while(|c| c.is_alphanumeric() || *c == '(').take(24).collect();
        *seen.entry(format!("{name} {head}")).or_default() += 1;
    };
    let mut r = Rng(0x2545f4914f6cdd1d);
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        eprintln!("PANIC while comparing {}", CURRENT.lock().map(|s| s.clone()).unwrap_or_default());
        hook(info)
    }));
    for i in 0..count {
        let s = url(&mut r);
        current_input("normalize", i, &s);
        let (a, b) = (
            reference::normalized_request_url(&s),
            candidate::normalized_request_url(&s),
        );
        if a != b {
            differ("normalize", i, &s, a, b);
        }
        class("normalize", if a.is_some() { "Some" } else { "None" });
    }
    let (p, list) = page_plan();
    let paging = Paging::new(50, None);
    for i in 0..count {
        let header = link_header(&mut r);
        let base = current(&mut r);
        let first = if r.chance(6) { current(&mut r) } else { base.clone() };
        let headers = [(String::from(r.pick(&["Link", "link", "LINK", "X-Link"])), header)];
        current_input("link", i, (&first, &base, &headers));
        macro_rules! result {
            ($m:ident) => {
                $m::decode_bound_paged_spelled(
                    &p,
                    &p.fetches[0],
                    list,
                    &paging,
                    $m::PageReply {
                        body: br#"{"data":[{"id":1}]}"#,
                        headers: &headers,
                        first_url: &first,
                        current_url: &base,
                    },
                )
            };
        }
        let (a, b) = (format!("{:?}", result!(reference)), format!("{:?}", result!(candidate)));
        if a != b {
            differ("link", i, (&first, &base, &headers), a, b);
        }
        let kind = if a.contains("Some(NextRequest") { "next" } else if a.starts_with("(Ok") { "final" } else { a.split('"').nth(1).unwrap_or("error") };
        class("link", kind);
    }
    for i in 0..count {
        let (p, args) = request_case(&mut r);
        let seal = if r.chance(2) { Some("s") } else { None };
        current_input("request", i, (&p, &args, seal));
        let req = |link: exact_core_data::FetchLink| {
            (link.request)(&p, &p.fetches[0], &args, seal)
                .map(|x| (x.method, x.url, x.headers, String::from_utf8(x.body).unwrap()))
        };
        let (a, b) = (format!("{:?}", req(reference::FETCHES)), format!("{:?}", req(candidate::FETCHES)));
        if a != b {
            differ("request", i, (&p, &args), a, b);
        }
        let kind = if a.starts_with("Ok") { "Ok" } else { a.split("Str(\"").nth(2).unwrap_or("").split('`').next().unwrap_or("") };
        class("request", kind);
    }
    let reported = reference::with_pages(reference::FAILURE_RECORDS);
    let actual = candidate::with_pages(candidate::FAILURE_RECORDS);
    for i in 0..count {
        let (p, t, kind, pointer) = graphql_case(&mut r);
        let body = reply(&mut r, pointer, kind);
        let b = body.as_bytes();
        let row = &p.fetches[0];
        current_input("graphql", i, (&p, &body));
        let a1 = format!("{:?}", reference::decode(&p, row, t, b, None).0);
        let b1 = format!("{:?}", candidate::decode(&p, row, t, b, None).0);
        let a2 = format!("{:?}", reference::decode_bound_flat(&p, row, t, b).0);
        let b2 = format!("{:?}", candidate::decode_bound_flat(&p, row, t, b).0);
        let a3 = format!("{:?}", reported.page.unwrap()(&p, row, t, b, (1024, 65536)));
        let b3 = format!("{:?}", actual.page.unwrap()(&p, row, t, b, (1024, 65536)));
        let a4 = format!("{:?}", reported.failure.unwrap()(&p, row, t, b));
        let b4 = format!("{:?}", actual.failure.unwrap()(&p, row, t, b));
        if (&a1, &a2, &a3, &a4) != (&b1, &b2, &b3, &b4) {
            differ("graphql", i, (&p, &body), (a1, a2, a3, a4), (b1, b2, b3, b4));
        }
        class("graphql", &a3);
    }
    for (k, v) in seen {
        eprintln!("{v:>8} {k}");
    }
    println!("{count}");
}
