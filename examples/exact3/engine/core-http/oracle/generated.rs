extern crate alloc;
include!("pairs.rs");
include!(concat!(
    env!("RUST_TREE"),
    "/engine/core-http/tests/streaming.rs"
));
use exact_core_http as stock;
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, Ordering};
struct RefuseLarge;
static REFUSE: AtomicBool = AtomicBool::new(false);
#[global_allocator]
static ALLOC: RefuseLarge = RefuseLarge;
unsafe impl GlobalAlloc for RefuseLarge {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if layout.size() >= 4096 && REFUSE.load(Ordering::Relaxed) {
            return std::ptr::null_mut();
        }
        System.alloc(layout)
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout)
    }
}
fn row(id: u32) -> String {
    format!(r#"{{"id":{id},"label":"x","count":1}}"#)
}
const NAMES: &[&str] = &["id", "label", "count"];
fn allocation() {
    let (mut s, p) = mount(ROWS);
    let body = format!("[{}]", (0..512).map(row).collect::<Vec<_>>().join(","));
    let reverse = format!("[{}]", row(511));
    let d = StreamingJsonDecoder::new(NAMES, 2000);
    let receipt = d
        .decode(body.as_bytes(), s.collection(p).unwrap())
        .unwrap()
        .0;
    s.turn(|t| t.apply_keyed(receipt)).unwrap();
    let old = s.collection(p).unwrap();
    for (raw, budget, expected) in [
        (&body, 0, None),
        (&body, 2000, None),
        (&reverse, 0, Some(CoreFault::BudgetExceeded)),
        (&reverse, 2000, Some(CoreFault::AllocationRefused)),
    ] {
        let k = candidate::StreamingJsonDecoder::new(NAMES, budget);
        REFUSE.store(true, Ordering::Relaxed);
        let result = k.ingest(raw.bytes(), old, |_| Ok(())).err();
        REFUSE.store(false, Ordering::Relaxed);
        assert_eq!(result, expected);
    }
}
fn tokens(pairs: &mut Pairs, g: &mut Seed, i: usize) {
    let limit = g.one(&[0, 1, 2, 4, 8, 19, 20, 63, 64, 65, 512]);
    let max = g.one(&[0, 1, 3, 4, 31, 32, 63, 64, 65, 512]);
    let kind = g.one(&[
        WireKind::Bool,
        WireKind::I64,
        WireKind::U32,
        WireKind::Null,
        WireKind::Bytes,
        WireKind::Utf8,
    ]);
    let escape = g.one(&[
        "\\t",
        "\\uD83D\\uDE80",
        "\\uD800",
        "\\u+041",
        "\\uDC00",
        "\\n",
        "\\/",
        "\\u0000",
        "\n",
        "💡",
        "\\\"",
        "\0",
        "a",
        "",
    ]);
    let mut quoted = format!(
        "\"{}{}{}\"",
        "x".repeat(g.one(&[0, 1, 31, 32, 62, 63, 64, 65])),
        escape,
        g.pick(9999)
    )
    .into_bytes();
    if i % 3 == 0 {
        quoted = g
            .one(&[
                r#""id""#,
                r#""la\u0062el""#,
                r#""""#,
                r#""count""#,
                r#""unfinished"#,
            ])
            .as_bytes()
            .to_vec();
    }
    let num = format!(
        "{}{}{}{}",
        g.one(&["", "-", "+", "0"]),
        g.pick(100000),
        g.one(&["", ".0", ".", "e+", "e-", "e", ".01e"]),
        g.pick(40)
    );
    let mut raw = match g.pick(7) {
        0 => quoted.clone(),
        1 => format!("[{num},{}]", g.pick(257)).into_bytes(),
        2 => format!(r#"{{"key":[true,null,{num}]}}"#).into_bytes(),
        3 => g
            .one(&[
                "null",
                "true",
                "false",
                "tru",
                "-9223372036854775808",
                "0",
                "4294967296",
                "[]",
            ])
            .as_bytes()
            .to_vec(),
        4 => {
            let n = g.one(&[1, 2, 62, 63, 64, 65]);
            format!("{}{}{}", "[".repeat(n), num, "]".repeat(n)).into_bytes()
        }
        _ => num.into_bytes(),
    };
    if i % 2 == 0 {
        raw.splice(0..0, g.one(&[" ", "\t\r\n", "\x0c", ""]).bytes());
    }
    for v in [&mut raw, &mut quoted] {
        if i < 256 {
            v[0] = i as u8;
        } else if i % 5 == 0 {
            let at = g.pick(v.len());
            v[at] = g.pick(256) as u8;
        }
        if i % 11 == 0 {
            v.truncate(g.pick(v.len() + 1));
        }
    }
    let depth = g.one(&[0, 1, 62, 63, 64]);
    let wanted = g.one(&[34, 91, 44, 123, 0, 32]);
    macro_rules! token {
        ($name:literal,$v:expr,$t:ident,$expr:expr) => {{
            macro_rules! read {
                ($ty:path) => {{
                    let mut $t = <$ty>::new($v.iter().copied(), limit);
                    let out = $expr;
                    // The cursor check must not count as a call by the operation.
                    let end = HITS.get();
                    let next = $t.peek();
                    HITS.set(end);
                    (out, next)
                }};
            }
            pairs.pair(
                $name,
                (&$v, limit, max, kind, depth, wanted),
                read!(stock::Tokens<_>),
                || read!(candidate::Tokens<_>),
            );
        }};
    }
    token!("peek", raw, t, t.peek());
    token!("next", raw, t, t.next());
    token!("space", raw, t, t.space());
    token!("take", raw, t, t.take(wanted));
    token!("expect", raw, t, t.expect(wanted));
    token!("literal", raw, t, t.literal(b"true"));
    token!("name", quoted, t, t.name(NAMES, max));
    token!("bounded", quoted, t, t.string_bounded(max));
    token!("string", quoted, t, {
        let mut s = String::new();
        let result = t.string(|v| {
            s.push_str(v);
            Ok(())
        });
        (result, s)
    });
    token!("value", raw, t, t.value(kind, max as u32));
    token!("skip", raw, t, t.skip(depth));
}
fn main() {
    allocation();
    let mut pairs = Pairs::default();
    let mut g = Seed(712944);
    let (mut s, p) = mount(ROWS);
    let start = format!("[{},{},{}]", row(1), row(2), row(3));
    let receipt = StreamingJsonDecoder::new(NAMES, 30)
        .decode(start.as_bytes(), s.collection(p).unwrap())
        .unwrap()
        .0;
    s.turn(|t| t.apply_keyed(receipt)).unwrap();
    let old = s.collection(p).unwrap();
    let mut left = mount(ROWS);
    let mut right = mount(ROWS);
    for i in 0..1_000_000 {
        tokens(&mut pairs, &mut g, i);
        let budget = g.one(&[0, 1, 2, 3, 16, 512]);
        let unknown = g.one(&[
            "",
            r#","extra":{"x":[true,0,null]}"#,
            r#","id":1"#,
            ",",
            "\n",
        ]);
        let label = g.one(&["", "x", "λ", "\\ud800", "\\u0041", "\\n", "\n", "🧭"]);
        let tail = g.one(&["", " ", "", "x", "\n"]);
        let mut raw = format!(
            r#"[{{"id":{},"label":"{label}","count":{}{unknown}}},{}]{tail}"#,
            g.pick(6),
            g.pick(999999),
            row(g.pick(5) as u32)
        )
        .into_bytes();
        if i < 256 {
            raw[0] = i as u8;
        } else if i % 7 == 0 {
            let at = g.pick(raw.len());
            raw[at] = g.pick(256) as u8;
        }
        if i % 13 == 0 {
            raw.truncate(g.pick(raw.len() + 1));
        }
        let r = StreamingJsonDecoder::new(NAMES, budget);
        let k = candidate::StreamingJsonDecoder::new(NAMES, budget);
        macro_rules! receipt {
            ($d:expr,decode) => {
                $d.decode(&raw, old)
                    .map(|(v, c)| (format!("{v:?}"), c.operations()))
            };
            ($d:expr,stream) => {{
                let mut bytes = raw.iter().copied();
                let result = $d
                    .decode_stream(&mut bytes, old)
                    .map(|(v, c)| (format!("{v:?}"), c.operations()));
                (result, bytes.len())
            }};
        }
        macro_rules! collect {
            ($d:expr,$stream:expr) => {{
                let mut bytes = raw.iter().copied();
                let mut edits = vec![];
                let mut sink = |e: KeyedEdit| {
                    edits.push(e);
                    Ok(())
                };
                let result = if $stream {
                    $d.ingest(&mut bytes, old, &mut sink)
                } else {
                    $d.ingest_body(&raw, old, &mut sink)
                };
                (
                    result.map(|c| c.operations()),
                    bytes.len(),
                    format!("{edits:?}"),
                )
            }};
        }
        pairs.pair("decode", (&raw, budget), receipt!(r, decode), || {
            receipt!(k, decode)
        });
        pairs.pair("stream", (&raw, budget), receipt!(r, stream), || {
            receipt!(k, stream)
        });
        pairs.pair("ingest", (&raw, budget), collect!(r, true), || {
            collect!(k, true)
        });
        pairs.pair("body", (&raw, budget), collect!(r, false), || {
            collect!(k, false)
        });
        if i % 128 == 0 {
            left = mount(ROWS);
            right = mount(ROWS);
        }
        macro_rules! delivery {
            ($d:expr,$side:ident) => {{
                let (s, p) = &mut $side;
                let base = s.collection(*p).unwrap().base();
                let door = s.door();
                let cap = door
                    .issue(door.ui_scope(), exact_core::door::CapabilityClass::Resource)
                    .unwrap();
                let verdict = $d.deliver(s, cap, base, &raw).map(|c| c.operations());
                if let Some(rev) = s.take_revision() {
                    s.acknowledge(rev.epoch).unwrap();
                }
                let c = s.collection(*p).unwrap();
                (
                    verdict,
                    c.base(),
                    c.iter()
                        .map(|id| (id, c.row(id).unwrap().fields().to_vec()))
                        .collect::<Vec<_>>(),
                )
            }};
        }
        pairs.pair("deliver", (&raw, budget), delivery!(r, left), || {
            delivery!(k, right)
        });
    }
    pairs.report();
}
