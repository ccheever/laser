// Reuse the production projection into Rust types. The other side of each
// comparison links the unmodified release crate from Cargo's artifact stream.
#![allow(dead_code)]
mod controls;
mod scaling;
mod layout {
    use super::ffi;
    use exact_sdui_server::{DiagramLowering, DiagramSpec, DiagramTextLabel};
    include!(concat!(env!("ORACLE_WORK"), "/abi/layout.rs"));
}
fn graph(i: u32, x: u32) {
    use reference::{DiagramEdge, DiagramKind, DiagramNode, DiagramSpec};
    let n = 2 + x % 5;
    let edges = if i % 8 == 0 {
        vec![(0, 1), (1, 0), (0, 0)]
    } else {
        (0..x % 10)
            .map(|j| (x.rotate_left(3 * j) % n, x.rotate_right(5 * j) % n))
            .collect()
    };
    let spec = DiagramSpec {
        kind: DiagramKind::Flowchart,
        nodes: (0..n)
            .map(|j| DiagramNode {
                id: j.to_string(),
                label: format!("λ{i}.{j}"),
            })
            .collect(),
        edges: edges
            .into_iter()
            .map(|(u, v)| DiagramEdge {
                from: u.to_string(),
                to: v.to_string(),
                label: (x & 16 != 0).then(|| format!("{u}-{v}")),
            })
            .collect(),
    };
    let expected = reference::layout_diagram(&spec);
    let actual = layout::layout_diagram(&spec);
    assert_eq!(expected, actual, "flowchart {spec:?}");
    if let (Ok(a), Ok(b)) = (expected, actual) {
        let coords = |d: &reference::DiagramLowering| {
            std::iter::once([d.width, d.height, 0., 0.])
                .chain(d.labels.iter().map(|l| [l.x, l.y, l.width, l.height]))
                .map(|row| row.map(f32::to_bits))
                .collect::<Vec<_>>()
        };
        assert_eq!(coords(&a), coords(&b), "flowchart {spec:?}");
    }
}
use exact_sdui_server as reference;
use ss_bindings::ffi;
use std::collections::BTreeMap;
mod requests {
    use exact_sdui_server::JsonlDiagnostic;
    use ss_bindings::routes::ffi as route_ffi;
    use std::{collections::BTreeMap, io::Write};
    struct DemoState {
        revision: u32,
        server_clicks: u32,
        include_unknown: bool,
    }
    include!(concat!(env!("ORACLE_WORK"), "/abi/http/source.rs"));

    fn k_read(input: &[u8]) -> Option<(String, String, BTreeMap<String, String>)> {
        let mut bytes = vec![0; input.len()];
        let mut dir = vec![0; 5 + input.len() * 2];
        for line in input
            .split_inclusive(|v| *v == 10)
            .chain(std::iter::once(&[][..]))
        {
            match route_ffi::ss_request_line(line, &mut bytes, &mut dir).unwrap() {
                0 => return None,
                1 => continue,
                2 => break,
                other => panic!("unexpected status {other} reading {input:?}"),
            }
        }
        let get = |span: u64| {
            let i = span as u32 as usize;
            String::from_utf8(bytes[i..i + (span >> 32) as usize].to_vec()).unwrap()
        };
        let headers = dir[5..3 + dir[1] as usize]
            .chunks_exact(2)
            .map(|r| (get(r[0]), get(r[1])))
            .collect();
        Some((get(dir[3]), get(dir[4]), headers))
    }

    pub fn compare(i: u32, x: u32, authority: &str) {
        let mut input =
            format!("GET /{i}?t={x} HTTP/1.1\r\nHost: {authority}\r\nK: a\nk: ").into_bytes();
        input.push(x as u8);
        if i % 3 != 0 {
            input.extend(b"\n\r\nignored");
        }
        if i % 13 == 0 {
            input.truncate((x as usize) % input.len())
        }
        assert_eq!(read_request(&input), k_read(&input), "request {input:?}");
        let section = match i % 4 {
            0 => "study",
            1 => "finance",
            2 => "overview",
            _ => authority,
        };
        let accept = if i % 3 == 0 {
            "application/vnd.exact.x3rs+stream"
        } else {
            "text/plain"
        };
        let epoch = if i % 7 == 0 {
            format!("+{i}")
        } else {
            x.to_string()
        };
        let id = match i % 4 {
            0 => format!("0x{x:x}"),
            1 => format!("{x:x}"),
            2 => format!("0X{x:x}"),
            _ => x.to_string(),
        };
        let seq = if i % 13 == 0 {
            format!("{x} ")
        } else {
            i.to_string()
        };
        let fields = BTreeMap::from([
            ("accept".into(), accept.into()),
            ("x-exact-push-epoch".into(), epoch.clone()),
            ("x-exact-skeleton-id".into(), id.clone()),
            ("x-exact-last-seq".into(), seq.clone()),
        ]);
        let expected = negotiate(
            &fields,
            &BTreeMap::from([("section".into(), section.into())]),
        );
        let mut v = [0; 3];
        let mask = route_ffi::ss_negotiate(
            section.as_bytes(),
            accept.as_bytes(),
            epoch.as_bytes(),
            id.as_bytes(),
            seq.as_bytes(),
            &mut v,
        )
        .unwrap();
        let actual = (
            ["overview", "finance", "study"][(mask & 3) as usize],
            mask & 4 != 0,
            (mask & 8 != 0).then_some(v[0]),
            (mask & 16 != 0).then_some(v[1]),
            (mask & 64 != 0).then_some(v[2]),
        );
        assert_eq!(expected, actual, "request headers {section:?} {fields:?}");
    }
}
mod template {
    pub fn span(pool: &mut Vec<u8>, s: &str) -> u64 {
        let p = pool.len();
        pool.extend(s.as_bytes());
        (s.len() as u64) << 32 | p as u64
    }
}
mod expr {
    use exact_sdui_server::{ParseCtx, ParseError};
    use exact_sdui_wire::{
        BinaryOp, FormulaExpr, InterpPart, MathFn, NumFmt, ScalarValue, UnaryOp,
    };
    include!("adapter/expr_parser.rs");
}
mod tex {
    include!("adapter/math.rs");
}
mod sdk {
    include!("adapter/sdk.rs");
}
mod example {
    use std::collections::BTreeMap;
    include!(env!("EXAMPLE"));
    pub fn query(s: &str) -> (&str, BTreeMap<String, String>) {
        parse_query(s)
    }
    pub fn host(h: &BTreeMap<String, String>) -> String {
        request_host_name(h, "local")
    }
    pub mod k {
        use super::BTreeMap;
        include!("adapter/example.rs");
        pub fn query(s: &str) -> (&str, BTreeMap<String, String>) {
            parse_query(s)
        }
        pub fn host(h: &BTreeMap<String, String>) -> String {
            request_host_name(h, "local")
        }
    }
    pub fn compare(s: &str, host: &str) {
        assert_eq!(parse_query(s), k::query(s), "query {s:?}");
        let headers = BTreeMap::from([("host".to_owned(), host.to_owned())]);
        assert_eq!(
            request_host_name(&headers, "local"),
            k::host(&headers),
            "host {host:?}"
        );
    }
}

fn line(s: &str) {
    let mut compiler = reference::JsonlCompiler::new();
    let expected = compiler.feed_line(s);
    let mut state = [0; 1825];
    assert!(ffi::ss_jsonl_new(&mut state).unwrap());
    let mut dst = [0; 1024];
    let mut sizes = [0; 2];
    let mut rejected = [0; 1536];
    let mut arena = [0; 3072];
    let mut pool = [0; 1024];
    let r = ffi::ss_jsonl_feed_line_checked(
        s.as_bytes(),
        &mut state,
        &mut pool,
        &mut arena,
        &mut [0; 512],
        &mut [0; 4096],
        &mut rejected,
        &mut [0; 3072],
        &mut dst,
        &mut sizes,
    )
    .unwrap();
    if r as u32 == 1 {
        let e = reference::JsonlCompiler::new()
            .feed_line_checked(s)
            .unwrap_err();
        let mut buf = [0; 512];
        let n = ffi::ss_diagnostic(r, &rejected, &state, &[], &[], &mut buf, &mut [0; 3]).unwrap();
        assert_eq!(e.message.as_bytes(), &buf[..n as usize], "syntax {s:?}");
    }
    if matches!(r as u32, 11 | 12 | 14) {
        let original = reference::JsonlCompiler::new()
            .feed_line_checked(s)
            .unwrap_err();
        let mut spans = [0, 0, r as u32 as u64];
        let mut hint = [0; 512];
        let n =
            ffi::ss_diagnostic(r, &rejected, &state, &arena, &pool, &mut hint, &mut spans).unwrap();
        let bytes = |v: u64| &pool[v as u32 as usize..v as u32 as usize + (v >> 32) as usize];
        let mut ends = [0; 4];
        let mut out = [0; 1024];
        assert!(
            ss_bindings::routes::ffi::ss_describe(
                spans[2] as u32,
                bytes(spans[0]),
                bytes(spans[1]),
                &hint[..n as usize],
                &mut out,
                &mut ends
            )
            .unwrap(),
            "{s:?}"
        );
        assert_eq!(original.op.as_bytes(), bytes(spans[0]), "{s:?}");
        let mut start = 0;
        for (end, text) in ends.into_iter().zip([
            original.code.as_str(),
            original.field.as_str(),
            original.message.as_str(),
            original.fix.as_deref().unwrap_or(""),
        ]) {
            assert_eq!(text.as_bytes(), &out[start..end as usize], "{s:?}");
            start = end as usize;
        }
    }
    let got = match r as u32 {
        0 => Ok(sizes
            .into_iter()
            .filter(|&n| n > 0)
            .scan(0, |p, n| {
                let start = *p;
                *p += n as usize;
                Some(reference::StreamFrame {
                    bytes: dst[start..*p].to_vec(),
                    degraded_calcs: state[11] as usize,
                })
            })
            .collect()),
        7 => Err(exact_sdui_wire::WireError::BudgetExceeded),
        1..=4 | 6 | 11 | 12 | 14 => Err(exact_sdui_wire::WireError::InvalidTag),
        _ => panic!("unexpected status {r} for {s:?}"),
    };
    assert_eq!(expected, got, "line {s:?}");
    assert_eq!(compiler.line_no() as u64, state[13], "line {s:?}");
    assert_eq!(compiler.version() as u64, state[9], "line {s:?}");
}
fn batch(index: u32, x: u32) {
    let title = format!("x{index}");
    let sep = if x & 1 != 0 { "\r\n" } else { "\n" };
    let s=format!("{{\"op\":\"init\",\"id\":\"{title}\"}}{sep}{{\"op\":\"node\",\"kind\":\"text\",\"text\":\"{x}\"}}{sep}{{\"op\":\"done\"}}{sep}");
    let (expected, degraded) =
        reference::JsonlCompiler::compile_document(&s).unwrap_or_else(|e| panic!("{s:?} {e:?}"));
    let mut state = [0; 1825];
    let mut bytes = [0; 4096];
    let mut marks = [0; 11];
    let mut pool = [0; 4096];
    let mut heap = [0; 2048];
    let mut tmp = [0; 2048];
    let r = ffi::ss_jsonl_compile_document(
        s.as_bytes(),
        &mut state,
        &mut pool,
        &mut heap,
        &mut [0; 512],
        &mut [0; 2048],
        &mut [0; 512],
        &mut tmp,
        &mut bytes,
        &mut marks,
    )
    .unwrap();
    assert_eq!(r as u32, 0, "batch {s:?}");
    assert_eq!(marks[0] as usize, expected.len(), "batch {s:?}");
    assert_eq!(state[11] as usize, degraded, "batch {s:?}");
    let mut start = 0;
    for (j, frame) in expected.iter().enumerate() {
        let end = marks[1 + 2 * j] as usize;
        assert_eq!(frame.bytes, &bytes[start..end], "batch {s:?}");
        assert_eq!(
            frame.degraded_calcs,
            marks[2 + 2 * j] as usize,
            "batch {s:?}"
        );
        start = end;
    }
    assert_eq!(start, (r >> 32) as usize, "batch {s:?}");
    let preview = reference::dry_run_widget(&s);
    let mut result = [0; 16];
    let status =
        ffi::ss_dry_run_widget(&state, &heap, 0, &mut pool, &mut tmp, &mut result).unwrap();
    let texts = result[6..6 + result[5] as usize]
        .iter()
        .map(|&v| {
            let a = v as u32 as usize;
            std::str::from_utf8(&pool[a..a + (v >> 32) as usize])
                .unwrap()
                .to_owned()
        })
        .collect();
    let actual = reference::DryRunReport {
        ok: status == 0,
        skeleton_id: (result[1] != 0).then_some(result[0]),
        wire_bytes: result[1] as usize,
        degraded_calcs: result[2] as usize,
        node_count: result[3] as usize,
        cell_count: result[4] as usize,
        preview_texts: texts,
        diagnostics: Vec::new(),
    };
    assert_eq!(preview, actual, "dry run {s:?}");
}

fn site_directory(i: u32, x: u32) {
    use ss_bindings::routes::ffi as http;
    let mut map = BTreeMap::new();
    let mut buf = [0; 512];
    let mut dir = [0; 12];
    let key = format!("p/{i}");
    let other = format!("p\\{i}");
    for (name, bytes) in [
        ("zz", &b"body"[..]),
        (&other, &x.to_le_bytes()),
        ("", b""),
        ("p", b"head"),
        (&key, &i.to_le_bytes()),
    ] {
        map.insert(name.replace('\\', "/"), bytes.to_vec());
        assert!(http::ss_site_store(name.as_bytes(), bytes, true, &mut buf, &mut dir).unwrap());
    }
    for name in ["zz", "", &key, "p", &other, "no"] {
        let span = http::ss_site_lookup(&buf, name.as_bytes(), &dir).unwrap();
        let at = span as u32 as usize;
        let got = (span != u64::MAX).then(|| &buf[at..at + (span >> 32) as usize]);
        assert_eq!(map.get(name).map(Vec::as_slice), got);
    }
}

fn policy(index: u32, x: u32) {
    let src = match x % 6 {
        0 => format!(r#"{{"policies":{{"p{index}":null,"q":{x}}}}}"#),
        1 => format!(r#"{{"policies":{{"a":"old","a":"{index}"}}}}"#),
        2 => format!(r#"{{"policies":{{"λ":"{index}","r":[1,2]}}}}"#),
        3 => format!(r#"{{"policies":{{"p{index}":{{"a":true}}}}}}"#),
        4 => format!(r#"{{"policies":{x}}}"#),
        _ => format!(r#"{{"policies":{{"index.html":"default-src {x}"}}}}"#),
    };
    let v: serde_json::Value = serde_json::from_str(&src).unwrap();
    let mut pool = [0; 256];
    let mut pairs = [0; 12];
    let r = ffi::ss_site_policies(
        src.as_bytes(),
        &mut [0; 256],
        &mut [0; 1024],
        &mut pool,
        &mut [0; 512],
        &mut pairs,
    )
    .unwrap();
    if let Some(fields) = v["policies"].as_object() {
        assert_eq!(r, (fields.len() as u64) << 33, "policies {src:?}");
        let get = |v: u64| {
            let a = v as u32 as usize;
            std::str::from_utf8(&pool[a..a + (v >> 32) as usize]).unwrap()
        };
        for (j, (name, value)) in fields.iter().enumerate() {
            assert_eq!(name, get(pairs[2 * j]), "policies {src:?}");
            let item = pairs[2 * j + 1];
            assert_eq!(
                value.as_str(),
                (item != u64::MAX).then(|| get(item)),
                "policies {src:?}"
            );
        }
    } else {
        assert_eq!(r, 3, "policies {src:?}");
    }
}

// The original session compares f64 values, then encodes the changed
// values. Only the final numeric payload of the one-patch frame can be NaN.
fn float_session(screen: &reference::CompiledScreen, i: u32, x: u32) {
    use exact_sdui_wire::ScalarValue;
    let mut session = reference::ScreenSession::new(screen.clone());
    let mut initial = [0; 6];
    let mut state = [0; 6];
    let k = 1u64 << 32;
    assert_eq!(
        ffi::ss_session_seed(
            screen.skeleton_id,
            b"z1",
            &[u64::MAX, 0, k, k + 1],
            &[1, k],
            &mut initial,
            &mut state
        )
        .unwrap(),
        6
    );
    let bits = match i % 16 {
        0 => 0,
        1 => (-0.0f64).to_bits(),
        2 => f64::INFINITY.to_bits(),
        3 => f64::NEG_INFINITY.to_bits(),
        4 => f64::NAN.to_bits(),
        5 => 1,
        _ => (u64::from(x) << 32) | u64::from(i),
    };
    for v in [
        bits,
        if bits << 1 == 0 {
            bits ^ (1 << 63)
        } else {
            bits
        },
    ] {
        let want = session.diff(&[("z", ScalarValue::Number(f64::from_bits(v)))]);
        let mut buf = [0; 128];
        let r = ffi::ss_screen_session_diff(b"z1", &mut state, &[k, 0, v], &mut buf).unwrap();
        match want {
            Ok(bytes) => {
                assert_eq!(r as u32, 0, "{v:x}");
                let expected = bytes.as_deref().unwrap_or_default();
                let actual = &buf[..(r >> 32) as usize];
                if f64::from_bits(v).is_nan() && !expected.is_empty() {
                    let at = expected.len() - 8;
                    assert_eq!(expected.len(), actual.len());
                    assert_eq!(expected[..at], actual[..at]);
                    for frame in [expected, actual] {
                        assert!(f64::from_le_bytes(frame[at..].try_into().unwrap()).is_nan());
                    }
                } else {
                    assert_eq!(expected, actual, "{v:x}");
                }
            }
            Err(e) => {
                assert_eq!(e.code, "WIRE_LIMIT");
                assert_eq!(r as u32, 5);
            }
        }
        assert_eq!(session.seq(), state[1]);
    }
}

fn main() {
    if let Some(entry) = std::env::args().nth(1) {
        controls::check::<true>(&entry);
        panic!("returning Rust passed for {entry}");
    }
    for entry in include_str!(concat!(env!("ORACLE_WORK"), "/abi/entries.txt")).lines() {
        controls::check::<false>(entry);
    }
    assert_eq!(ss_bindings::grow(1usize << 31), u32::MAX as usize);
    assert_eq!(ss_bindings::extent((1usize << 31) * 3), u32::MAX as usize);
    scaling::measure();
    let mut template = reference::ScreenTemplate::new("s", "", 1);
    template.column(reference::StyleSpec::default(), |col| {
        col.slot_text("z", reference::StyleSpec::default(), "1")
    });
    let screen = template.compile(1).unwrap();
    assert_eq!(screen.slots["z"], 1);
    let seed = 0x12d7_cafeu32;
    let mut x = seed;
    let cells = BTreeMap::from([("x".into(), 0)]);
    let calcs = BTreeMap::new();
    let ctx = reference::ParseCtx {
        cells: &cells,
        calcs: &calcs,
        tables: &[],
        loop_var: None,
    };
    let mut count = 0;
    for i in 0..1_000_000u32 {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        let y = x as usize;
        let z = (x >> 16) as usize;
        let digit = y % 10007;
        let control = char::from((x >> 24) as u8);
        let scheme = ["https", "wss", "http", "ws", "ftp", "HTTPS", "", "https"][z % 8];
        let host = match (y >> 6) % 13 {
            0 => format!("127.{}.{}.{}", z % 258, (z >> 3) % 256, y % 256),
            1 => "localhost".into(),
            2 => "[::1]".into(),
            3 => format!("a{control}b"),
            4 => format!("α{z}.org"),
            5 => "".into(),
            6 => format!("[::{}{}]", "0:".repeat(z % 9), z % 3),
            7 => format!("[::{}1]", "0".repeat(z % 7)),
            8 => format!("[0::{}1]", "0".repeat(z % 7)),
            9 => format!("user{digit}@h"),
            10 => "127.0.0.1.5".into(),
            11 => "127.0.0.1".into(),
            _ => format!("localhost{digit}"),
        };
        let port = if y % 5 == 0 {
            String::new()
        } else {
            format!(":{}", y % 66000)
        };
        let authority = format!("{host}{port}");
        let url = format!("{scheme}://{authority}/p/{i}?a=b");
        let dev = (x >> 12) & 1 != 0;
        let expected = reference::validate_first_party_url(&url, dev);
        let before = ffi::last_call().1;
        let projected = sdk::validate_first_party_url(&url, dev);
        let last = if expected.is_ok() {
            ("ss_validate_first_party_url", before + 1)
        } else {
            ("ss_url_message", before + 2)
        };
        assert_eq!(ffi::last_call(), last, "url {url:?}");
        // Check the raw status and bytes independently of the projection.
        let status = ffi::ss_validate_first_party_url(url.as_bytes(), dev).unwrap();
        let mut bytes = [0; 128];
        let raw = if status == 0 {
            Ok(())
        } else {
            let n = ffi::ss_url_message(status, &mut bytes).unwrap();
            Err(std::str::from_utf8(&bytes[..n as usize]).unwrap())
        };
        assert_eq!(raw, expected, "native url {url:?} dev {dev}");
        assert_eq!(projected, raw, "projected url {url:?} dev {dev}");
        graph(i, x);
        let name = match y % 8 {
            0 => "flow",
            1 => "seq",
            2 => "sequence",
            3 => "flowchart",
            4 => "state",
            _ => &url,
        };
        let tag = reference::DiagramKind::from_name(name).map_or(255, |k| k as u32);
        assert_eq!(
            tag,
            ffi::ss_diagram_kind_from_name(name.as_bytes()).unwrap(),
            "kind {name:?}"
        );
        let q = format!(
            "/a/{i}?key=%{:02x}+{z}&v={digit}&%6bey{control}=%{:02X}%zz&x",
            x as u8,
            x >> 24
        );
        example::compare(&q, &authority);
        requests::compare(i, x, &authority);
        let op = [
            "+", "-", "*", "/", "%", "<=", "==", "&&", "or", "!=", ">", "^",
        ][z % 12];
        let formula = match y % 12 {
            0 => format!("x ? {digit} : ({z})"),
            1 => format!("x {op} ({z}"),
            2 => format!("max({digit},x)"),
            3 => format!("x{control}{digit}"),
            4 => format!("unknown{digit}"),
            5 => format!("abs(-{digit}){op}{z}"),
            6 => format!("x + \"{control}{z}\""),
            7 => "".into(),
            8 => format!("{}x{}", "(".repeat(z % 19), ")".repeat(z % 19)),
            9 => format!("x == {digit} {op} {z}"),
            10 => format!(
                "{digit}E{}{} != x {op} {digit}",
                ["+", "-", ""][z % 3],
                z % 400
            ),
            _ => format!("({digit} {op} {z})"),
        };
        let before = ffi::parser_calls();
        let f = reference::parse_formula(&formula, &ctx);
        assert_eq!(
            f,
            expr::parse_formula(&formula, &ctx),
            "formula {formula:?}"
        );
        let after = ffi::parser_calls();
        assert_eq!(
            after,
            (before.0 + 1, before.1 + usize::from(f.is_err())),
            "skipped formula call {formula:?}"
        );
        let text = match z % 4 {
            0 => format!("λ{i}\n{{{formula}}} {{x}}"),
            1 => format!("{{{formula}"),
            2 => format!("plain {i} {control}"),
            _ => format!("{{{formula}}}"),
        };
        let expected = reference::expr_parser::parse_interp(&text, &ctx);
        assert_eq!(
            expected,
            expr::parse_interp(&text, &ctx),
            "template {text:?}"
        );
        assert_eq!(
            ffi::parser_calls(),
            (after.0 + 1, after.1 + usize::from(expected.is_err())),
            "skipped interpolation call {text:?}"
        );
        let math = match y % 13 {
            0 => format!(r"\frac{{{z}}}{{x_{digit}}}"),
            1 => format!(r"\sqrt[{digit}]{{{z}}}"),
            2 => format!("x^{{{z}"),
            3 => format!(r"\bad{z}"),
            4 => format!("{control} + {z}"),
            5 => format!(r"\begin{{matrix}}{digit}&b\\{z}&d\end{{matrix}}"),
            6 => format!(r"\text{{{z} λ}}"),
            7 => String::new(),
            8 => format!("{{{z}}}^2"),
            9 => format!("{}x{}", "{".repeat(z % 19), "}".repeat(z % 19)),
            _ => format!("{digit}+{z}\n"),
        };
        assert_eq!(
            reference::parse_tex_to_math_ast(&math),
            tex::parse_tex_to_math_ast(&math),
            "math {math:?}"
        );
        assert_eq!(
            reference::compile_tex_to_wire(&math),
            tex::compile_tex_to_wire(&math),
            "wire {math:?}"
        );
        let doc = match y % 9 {
            0 => format!(r#"{{"op":"init","title":"{}"}}"#, "z".repeat(z % 258)),
            1 => format!(r#"{{"op":"init","id":"{}"}}"#, "x".repeat(z % 66)),
            2 => format!(r#"{{"op":"bad{digit}"}}"#),
            3 => format!(r#"{{"id":{digit}}}"#),
            4 => format!("{{\"op\":\"init\",\"id\":\"{control}{digit}\"}}"),
            5 => format!(r#"{{"op":"init","title":[{z},{{"a":true}}]}}"#),
            6 => format!(r#"{{"op":"init","id":{z}"#),
            7 => String::new(),
            _ => format!(r#"{{"op":"init","id":"{i}","title":"\u03bb\n{digit}"}}"#),
        };
        line(&doc);
        let section = ["cells", "calcs", "nodes"][z % 3];
        let bad = if x & 4 == 0 {
            format!(r#"{{"λ{i}.{digit}":0}}"#)
        } else {
            ["null", "false", "42", "[]"][z % 4].to_owned()
        };
        let patch = format!(r#"{{"op":"patch","{section}":{bad}}}"#);
        line(&patch);
        let field = [
            "surface", "tone", "emphasis", "padding", "gap", "align", "algn",
        ][z % 7];
        let val = if x & 4 == 0 {
            format!("\"bad{i}\"")
        } else {
            x.to_string()
        };
        line(&format!(
            r#"{{"op":"node","kind":"text","style":{{"{field}":{val}}}}}"#
        ));
        let bad = match z % 5 {
            0 => format!("missing{i}"),
            1 => format!("{} +", x),
            2 => format!("nope{}(i)", i),
            3 => format!("{} & i", x),
            _ => format!("{} + unknown", x),
        };
        let mut vals = [
            String::from("0"),
            String::from("1"),
            String::from("2"),
            String::from("3"),
        ];
        vals[y % 4] = serde_json::to_string(&bad).unwrap();
        line(&format!(
            r#"{{"op":"series","id":"s","from":{},"to":{},"x":{},"y":{}}}"#,
            vals[0], vals[1], vals[2], vals[3]
        ));
        let field = ["text", "label", "when"][z % 3];
        let bad = if field == "when" {
            format!("bad{i}")
        } else {
            format!("{{bad{i}}}")
        };
        line(&format!(
            r#"{{"op":"node","kind":"text","{field}":"{bad}"}}"#
        ));
        let mut series = serde_json::json!({"op":"series","id":"s","from":0,"to":x,"x":2,"y":3});
        let field = ["from", "to", "x", "y"][z % 4];
        if x & 1 == 0 {
            series.as_object_mut().unwrap().remove(field);
        } else {
            series[field] = match z % 3 {
                0 => serde_json::Value::Null,
                1 => serde_json::json!([]),
                _ => serde_json::json!({}),
            };
        }
        line(&series.to_string());
        batch(i, x);
        policy(i, x);
        site_directory(i, x);
        float_session(&screen, i, x);
        count += 1;
    }
    println!(
        "{}",
        serde_json::json!({"seed":seed,"cases_per_entry":count,"entries":[
            "validate_first_party_url","layout_diagram","diagram_kind","parse_query","request_host_name",
            "read_request","negotiate","parse_formula","parse_interp","parse_tex_to_math_ast",
            "compile_tex_to_wire","feed_line","patch_diagnostic","style_diagnostic","series_diagnostic","node_expression","series_field","float_session","compile_document","dry_run_widget","site_policies","site_directory"
        ]})
    );
}
