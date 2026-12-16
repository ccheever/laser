use exact_diag::{ids, Applicability, Diagnostic, Fix, Id};
use exact_engine_api::Mounted;
use exact_op::{Arg, Request};
use exact_session::api::selection::{
    Absence, Place, Selected, Selection, Stale, StaleSelection, Target,
};
use exact_studio::api::{Bounds, Input, Op as BoardOp};
use exact_style_api::{StyleOrigin, StyleRange, StyleTrace};
use serde_json::json;
use std::path::Path;

include!("private.rs");
include!("inspect.rs");

fn request(verb: &'static str, host: Option<&'static str>, target: Option<&str>) -> Request {
    Request {
        verb,
        host,
        target: target.map(str::to_owned),
        flags: Default::default(),
        args: Default::default(),
        argv: vec![],
        cwd: std::path::PathBuf::from("."),
    }
}

fn query(host: Option<&'static str>, name: Option<&str>, point: Option<&str>, emit: bool) {
    let mut r = request("select", host, name);
    r.args.insert("point", point.map(|p| Arg::String(p.into())));
    let (tag, x, y, error) = match target_query(&r) {
        Ok((_, Target::TestId(id))) => {
            assert_eq!(name, Some(id.as_str()));
            (0, 0, 0, String::new())
        }
        Ok((_, Target::Node(n))) => (1, n as u64, 0, String::new()),
        Ok((_, Target::Point([a, b]))) => (2, a.to_bits(), b.to_bits(), String::new()),
        Err(e) => (
            match e.message.as_str() {
                s if s.starts_with("give one") => 3,
                s if s.starts_with("give a current") => 4,
                s if s.starts_with("points") => 5,
                s if s.starts_with("give two") => 6,
                s => panic!("{s}"),
            },
            0,
            0,
            e.message,
        ),
    };
    let k = ffi::ses_select(
        host.unwrap_or("").as_bytes(),
        name.unwrap_or("").as_bytes(),
        point.unwrap_or("").as_bytes(),
        name.is_some(),
        point.is_some(),
    )
    .unwrap();
    assert_eq!(
        (k.tag, k.x, k.y),
        (tag, x, y),
        "{host:?} {name:?} {point:?}"
    );
    if tag >= 3 {
        let mut dst = [0; 128];
        let n = ffi::ses_inspect_target_error(tag, &mut dst).unwrap();
        assert_eq!(error.as_bytes(), &dst[..n as usize]);
    }
    if emit {
        println!("{}", json!(["target", host, name, point, tag, x, y, error]));
    }
}

fn fuzz() {
    let mut x = 0xa82fe345u32;
    let mut next = || {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        x
    };
    let parts = [
        "",
        ".",
        "+",
        "-",
        "0",
        "1e",
        "9",
        "00",
        "inf",
        "nan",
        "E+",
        "e-",
        "1e999",
        " ",
        "\u{a0}",
        ",",
        "\n",
        "\0",
        "π",
        "1.25",
        "4294967295",
    ];
    let mut count = 0;
    for value in [
        -0.0f64,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(1),
    ] {
        for point in [format!("{value:?},0"), format!("0,{value:?}")] {
            query(Some("web"), None, Some(&point), false);
            count += 1;
        }
    }
    for i in 0..std::env::args()
        .nth(2)
        .map_or(1_000_000, |s| s.parse().unwrap())
    {
        let mut s = String::new();
        for j in 0..2 {
            if j == 1 {
                s.push(',');
            }
            for _ in 0..next() % 5 {
                s.push_str(parts[next() as usize % parts.len()]);
            }
            if next() % 2 == 0 {
                s += &next().to_string();
            }
        }
        if i % 3 == 0 {
            let suffix = s.split_once(',').unwrap().0;
            query(None, Some(&format!("node {suffix}")), None, false);
        } else {
            query(Some("web"), None, Some(&s), false);
        }
        count += 1;
    }
    println!("{count}");
}

fn selections() {
    for s in [
        None,
        Some(""),
        Some("b"),
        Some("node"),
        Some("node "),
        Some("node +1"),
        Some("node 4294967295"),
        Some("node 4294967296"),
        Some("node -1"),
        Some("node 0"),
        Some("node 01"),
        Some("node 11x"),
    ] {
        query(None, s, None, true);
    }
    for p in [
        "",
        "0",
        ",1",
        "1,",
        "NaN,0",
        "0,-inf",
        "1e999,42",
        "-.0,+1.",
        "\u{2003}-1.5,\t+.5\r\n",
        "1,2,3",
        "1,2",
        "1e-324,5e-324",
        "-1.23e2,4e-1",
        "1,2\0",
        "01,0",
        "1 2,3",
    ] {
        query(Some("web"), None, Some(p), true);
    }
    for h in [None, Some("web#x"), Some("ios")] {
        query(h, None, Some("1,2"), true);
    }
    query(Some("web"), Some("a"), Some("1,2"), true);
    for (i, reason) in [
        Absence::Unselected,
        Absence::NotMounted,
        Absence::Ambiguous,
        Absence::ForeignPublication,
    ]
    .into_iter()
    .enumerate()
    {
        let s = Selection::Absent { reason };
        println!(
            "{}",
            json!(["describe", 1, i, 0, null, "", 0, 0, "", "", 0, describe(&s)])
        );
    }
    for (i, reason) in [Stale::Declaration, Stale::ComponentUse]
        .into_iter()
        .enumerate()
    {
        let s = Selection::Stale(StaleSelection {
            reason,
            file: "x.contract".into(),
            from_revision: "x".into(),
            to_revision: "z".into(),
        });
        println!(
            "{}",
            json!([
                "describe",
                2,
                i,
                0,
                null,
                "x.contract",
                0,
                0,
                "x",
                "z",
                0,
                describe(&s)
            ])
        );
    }
    for (node, id) in [
        (Some(3), Some("π")),
        (Some(u32::MAX), None),
        (None, None),
        (Some(1), Some("")),
    ] {
        let s = Selection::Mounted(Selected {
            place: Place {
                file: "a".into(),
                start: 10,
                end: 12,
            },
            node: Mounted {
                node,
                site: 1,
                use_id: None,
                test_id: id.map(str::to_owned),
                keys: Some(vec![]),
            },
            source_revision: "rev".into(),
            presented_revision: u64::MAX,
        });
        let mut dst = [0; 512];
        let Selection::Mounted(selected) = &s else {
            unreachable!()
        };
        for keys in [false, true] {
            let mut selected = selected.clone();
            selected.node.keys = keys.then(Vec::new);
            let n = ffi::ses_inspect_present(
                node.unwrap_or_default(),
                node.is_some(),
                keys,
                id.is_some(),
                id.unwrap_or_default().as_bytes(),
                &mut dst,
            )
            .unwrap();
            match selected.presented_node() {
                Ok(expected) => {
                    let address = format!("node {}", expected.node);
                    let label = selected.node.test_id.as_deref().unwrap_or(&address);
                    assert_eq!(&dst[..(n >> 32) as usize], address.as_bytes());
                    assert_eq!(
                        &dst[(n >> 32) as usize..n as u32 as usize],
                        label.as_bytes()
                    );
                }
                Err(error) => {
                    let len = ffi::ses_inspect_present_error(n, &mut dst).unwrap();
                    assert_eq!(&dst[..len as usize], error.as_bytes());
                }
            }
        }
        let n = ffi::ses_inspect_describe(
            0,
            0,
            node.unwrap_or_default(),
            id.is_some(),
            id.unwrap_or_default().as_bytes(),
            b"a",
            10,
            12,
            b"rev",
            b"",
            u64::MAX,
            &mut dst,
        )
        .unwrap();
        assert_eq!(&dst[..n as usize], describe(&s).as_bytes());
        println!(
            "{}",
            json!([
                "describe",
                0,
                0,
                node.unwrap_or(0),
                id,
                "a",
                10,
                12,
                "rev",
                "",
                u64::MAX,
                describe(&s)
            ])
        );
    }
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("pretty") {
        return generated_pretty();
    }
    if std::env::args().nth(1).as_deref() == Some("fuzz") {
        return fuzz();
    }
    if std::env::args().nth(1).as_deref() == Some("trace") {
        return generated_traces();
    }
    for s in ["a:1:2", "x:4"] {
        let p = ffi::ses_lookup(s.as_bytes()).unwrap();
        let r = position(s).unwrap();
        assert_eq!(
            (p.file, p.line, p.col),
            (r.file.len() as u32, r.line, r.col.unwrap_or(0))
        );
        assert_eq!(
            ffi::ses_provenance(s.as_bytes()).unwrap().kind == 2,
            r.col.is_some()
        );
    }
    selections();
    studio_cases();
    styles();
    lookup_cases();
}

fn studio_cases() {
    std::fs::write("scenarios.json", "[]").unwrap();
    for verb in [
        "studio declare",
        "studio select",
        "studio deselect",
        "studio input",
        "studio edit",
        "studio tick",
        "studio show",
    ] {
        for mask in 0..if verb == "studio input" { 20 } else { 4 } {
            let action = ["press", "type", "back", "wrong", ""][mask / 4];
            let mut r = request(verb, None, Some("scenarios.json"));
            let id = mask & 1 != 0;
            let has_text = mask & 2 != 0;
            let strings = [
                ("input", (!action.is_empty()).then_some(action)),
                ("id", id.then_some("a")),
                ("text", has_text.then_some("")),
                ("value", None),
            ];
            for (k, v) in strings {
                r.args.insert(k, v.map(|s| Arg::String(s.into())));
            }
            for (k, v) in [
                ("live", id.then_some(8)),
                ("refreshes", has_text.then_some(0)),
                ("wait", id.then_some(-1)),
            ] {
                r.args.insert(k, v.map(Arg::Integer));
            }
            let (op, input, bounded, live, refreshes, wait, error) = match board(&r) {
                Ok((op, b)) => {
                    let (tag, i, wait) = match op {
                        BoardOp::Declare(_) => (0, 0, 0),
                        BoardOp::Select(_) => (1, 0, 0),
                        BoardOp::Deselect(_) => (2, 0, 0),
                        BoardOp::Input { input, .. } => (
                            3,
                            match input {
                                Input::Press(_) => 0,
                                Input::Type { .. } => 1,
                                Input::Back => 2,
                            },
                            0,
                        ),
                        BoardOp::Edit { .. } => (4, 0, 0),
                        BoardOp::Tick { wait_ms } => (5, 0, wait_ms),
                        BoardOp::Read => (6, 0, 0),
                    };
                    (
                        tag,
                        i,
                        b.is_some() as u32,
                        b.map_or(0, |v| v.live),
                        b.map_or(0, |v| v.refreshes),
                        wait,
                        String::new(),
                    )
                }
                Err(e) => (8, 0, 0, 0, 0, 0, e.message),
            };
            let k = ffi::ses_inspect_studio(
                verb.as_bytes(),
                action.as_bytes(),
                id,
                has_text,
                id,
                has_text,
                8,
                0,
                if id { u64::MAX } else { 0 },
            )
            .unwrap();
            assert_eq!(
                (k.op, k.input, k.bounded, k.live, k.refreshes, k.wait_ms),
                (op, input, bounded, live as u64, refreshes as u64, wait)
            );
            println!(
                "{}",
                json!([
                    "board", verb, action, id, has_text, op, input, bounded, live, refreshes, wait,
                    error
                ])
            );
        }
    }
}

use ffi as k;
mod parts;
mod trace;

fn styles() {
    use exact_style_api::*;
    let app = Path::new(".");
    let at = |line| StyleRange {
        line,
        col: 2,
        start: 0,
        end: 2,
        end_line: line,
        end_col: 3,
        file: "design.forma".into(),
    };
    let selection = SelectedDeclaration {
        candidates: vec![at(3), at(4), at(5)],
        winner: Some(1),
        inputs: vec![
            SelectionInput::Condition {
                value: true,
                reads: vec!["one".into(), "two".into()],
            },
            SelectionInput::State {
                name: "hover".into(),
                value: false,
                reads: vec![],
            },
            SelectionInput::Mode {
                axis: "theme".into(),
                value: "dark".into(),
            },
        ],
    };
    let row = |origin| StyleValue {
        node: 42,
        property: "text_color".into(),
        value: "blue".into(),
        origin,
        selection: None,
    };
    let mut wide = row(StyleOrigin::Authored {
        range: at(7),
    });
    wide.value = "α\0@@@@@@@😀".repeat(18000);
    let wide = vec![wide.clone(), wide];
    assert_eq!(trace::render(&wide, app, parts::PAGE), text(&wide, app));
    let emit = |trace: StyleTrace| {
        let data = trace::project(&trace, app, None).unwrap();
        let result = text(&trace, app);
        assert_eq!(trace::render(&trace, app, 3), result);
        let mut dst = [0; 2048];
        let n = ffi::ses_style_read(&data, &mut dst).unwrap();
        let actual = if n < 0 {
            let size = ffi::ses_inspect_trace_error(n, &mut dst).unwrap();
            Err(String::from_utf8(dst[..size as usize].to_owned()).unwrap())
        } else {
            Ok(String::from_utf8(dst[..n as usize].to_owned()).unwrap())
        };
        assert_eq!(actual, result);
        println!("{}", json!(["style", data, result]));
    };
    emit(vec![]);
    for winner in [None, Some(0), Some(1), Some(2)] {
        let mut chosen = row(StyleOrigin::Shared {
            declaration: at(2),
            applying: at(7),
        });
        chosen.selection = Some(SelectedDeclaration {
            winner,
            ..selection.clone()
        });
        emit(vec![
            chosen,
            row(StyleOrigin::Inherited {
                node: 17,
                property: "direction".into(),
            }),
        ]);
    }
    for owner in [DefaultOwner::Platform, DefaultOwner::Css] {
        emit(vec![row(StyleOrigin::Default { owner })]);
    }
    emit(vec![row(StyleOrigin::Omitted {
        record: OmittedReader {
            token: "ink".into(),
            dial: "dial".into(),
            kind: "length".into(),
            value: "20".into(),
            applying: at(1),
            alias: at(2),
            declaration: at(3),
        },
        default: Box::new(StyleOrigin::ComponentDefault { range: at(9) }),
    })]);
    for (s, start, end) in [
        ("when dark  : blue", 0, 17),
        ("ink: x", 0, 6),
        ("x=y", 0, 3),
        ("μ\u{2003}x", 0, 6),
        ("μ", 0, 1),
        ("μ", 1, 2),
        ("μ", 1, 1),
        ("x", 1, 0),
        ("a", 0, 2),
        ("x", 0, 0),
        (" name", 0, 5),
        ("=red", 0, 4),
        ("ink", 0, 3),
        ("xwhen", 1, 5),
    ] {
        std::fs::write("design.forma", s).unwrap();
        let link = StyleRange {
            start,
            end,
            ..at(6)
        };
        emit(vec![row(StyleOrigin::Token {
            name: "outer".into(),
            links: vec![link.clone()],
            binding: Box::new(StyleOrigin::Token {
                name: "inner".into(),
                links: vec![link],
                binding: Box::new(StyleOrigin::Authored { range: at(10) }),
            }),
        })]);
    }
    // The first bad span must stop the adapter before the missing file.
    let first = StyleRange {
        start: 1,
        end: 1,
        ..at(6)
    };
    let missing = StyleRange {
        file: "absent.forma".into(),
        ..at(7)
    };
    std::fs::write("design.forma", "μ").unwrap();
    let trace = vec![row(StyleOrigin::Token {
        name: "outer".into(),
        links: vec![first, missing],
        binding: Box::new(StyleOrigin::Authored { range: at(10) }),
    })];
    let projection = trace::project(
        &trace,
        app,
        Some(|s, start, end| {
            let n = ffi::ses_inspect_link_status(s.as_bytes(), start, end).unwrap();
            if n >= 0 {
                return Ok(());
            }
            let mut dst = [0; 256];
            let len = ffi::ses_inspect_trace_error(n, &mut dst).unwrap();
            Err(String::from_utf8(dst[..len as usize].to_vec()).unwrap())
        }),
    );
    assert_eq!(projection.unwrap_err(), text(&trace, app).unwrap_err());
}

mod located;
fn lookup_cases() {
    for host in [
        None,
        Some(""),
        Some("web"),
        Some("web#4"),
        Some("ios"),
        Some("ios#x"),
        Some("iOS"),
        Some("ios2"),
    ] {
        println!("{}", json!(["ios", host, ios(host)]));
    }
    let raw = "a\0@🦕\n\t\\".repeat(18000);
    let large = vec![Mounted {
        site: 1,
        node: None,
        keys: Some(vec![raw.clone()]),
        test_id: Some(raw.clone()),
        use_id: None,
    }];
    assert_eq!(
        located::render(&raw, [0; 4], &large, parts::PAGE).unwrap(),
        located_text(&raw, [0; 4], &large)
    );
    assert_eq!(
        parts::text([&raw], |slot, dst| k::ses_inspect_line_text(&slot[0], dst)),
        format!("{raw}\n")
    );
    let compact = serde_json::to_vec(&large).unwrap();
    assert_eq!(
        parts::pretty(&compact, true, parts::PAGE).unwrap(),
        serde_json::to_string_pretty(&large).unwrap() + "\n"
    );
    for nodes in [
        vec![],
        vec![Mounted {
            site: 0,
            node: None,
            keys: None,
            test_id: None,
            use_id: None,
        }],
        vec![
            Mounted {
                site: u64::MAX,
                node: Some(1),
                keys: Some(vec!["a".into(), "b".into()]),
                test_id: Some("\n\t\0\"é\u{301}🎉".into()),
                use_id: Some(0),
            },
            Mounted {
                site: 8,
                node: Some(u32::MAX),
                keys: Some(vec![]),
                test_id: Some("".into()),
                use_id: None,
            },
        ],
    ] {
        let file = "badge.contract";
        let position = [1, 2, 3, 4];
        let mut dst = [0; 512];
        assert_eq!(
            located::render(file, position, &nodes, 4).unwrap(),
            located_text(file, position, &nodes)
        );
        let n = ffi::ses_inspect_located(
            file.as_bytes(),
            1,
            2,
            3,
            4,
            &located::project(&nodes).unwrap(),
            &mut dst,
        )
        .unwrap();
        assert_eq!(
            &dst[..n as usize],
            located_text(file, position, &nodes).as_bytes()
        );
        println!(
            "{}",
            json!([
                "located",
                located::project(&nodes).unwrap(),
                located_text(file, position, &nodes)
            ])
        );
    }
}

fn generated_traces() {
    use exact_style_api::*;
    let mut x = 0x25fd2356u32;
    let mut seen = 0;
    let app = Path::new(".");
    let mut dst = vec![0; 4096];
    // Build one small corpus per run. Vary byte windows over composed
    // declarations without rewriting a file for every comparison.
    let mut source = String::new();
    let mut spans = Vec::new();
    for word in [
        "when",
        "whenever",
        "ink",
        "μ",
        "💡",
        "when dark",
        "when\nwide",
        "\u{180e}",
        "\0",
        "",
    ] {
        for separator in [
            ":", "=", " ", "\n", "\u{85}", "\u{a0}", "\u{2003}", "\u{3000}", "\u{2029}",
            "\u{200b}", "",
        ] {
            for suffix in ["", "dark   : value", "\r\n\t", " = red", "π"] {
                let start = source.len() as u32;
                source.push_str(word);
                source.push_str(separator);
                source.push_str(suffix);
                spans.push((start, source.len() as u32));
                source.push('\n');
            }
        }
    }
    std::fs::write("links.forma", &source).unwrap();
    let mut stats = [0u64; 7];
    let mut omitted = 0;
    let mut defaults = 0;
    let mut links = 0;
    let mut refusals = 0;
    let mut conditions = 0;
    let mut missing_names = 0;
    let mut invalid_ranges = 0;
    for i in 0..std::env::args()
        .nth(2)
        .map_or(1_000_000, |s| s.parse().unwrap())
    {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        let name = ["", "\n", "a\0b", "π", "text_color", "💡", "abc\r\n"][x as usize % 7];
        let range = || StyleRange {
            file: name.into(),
            line: x,
            col: !x,
            start: 0,
            end: 0,
            end_line: x,
            end_col: !x,
        };
        let kind = (x % 7) as usize;
        stats[kind] += 1;
        let mut origin = match kind {
            0 => StyleOrigin::Inherited {
                node: x,
                property: name.into(),
            },
            1 => StyleOrigin::Shared {
                declaration: range(),
                applying: range(),
            },
            2 => StyleOrigin::ComponentDefault { range: range() },
            3 => StyleOrigin::Authored { range: range() },
            _ => {
                defaults += 1;
                StyleOrigin::Default {
                    owner: if x & 128 == 0 {
                        DefaultOwner::Platform
                    } else {
                        DefaultOwner::Css
                    },
                }
            }
        };
        let depth = 1 + (x >> 12) % 5;
        for layer in 0..depth {
            if layer > 0 && (x.rotate_left(layer) & 256) != 0 {
                omitted += 1;
                origin = StyleOrigin::Omitted {
                    record: OmittedReader {
                        token: name.into(),
                        dial: "dial".into(),
                        kind: "color".into(),
                        value: name.into(),
                        applying: range(),
                        alias: range(),
                        declaration: range(),
                    },
                    default: Box::new(origin),
                };
            } else {
                let mut chain = Vec::new();
                if layer == 0 || x % 19 == 0 {
                    for j in 0..(1 + u32::from(x % 23 == 0)) {
                        let (mut start, mut end) =
                            spans[(x.rotate_left(layer + 7 * j) as usize) % spans.len()];
                        match (i + j + layer) % 19 {
                            0 => end = u32::MAX,
                            1 => start = end + 1,
                            2 => end = start,
                            3 => start += 1,
                            4 => end = end.saturating_sub(1),
                            5 => end += 1,
                            _ => (),
                        }
                        chain.push(StyleRange {
                            file: "links.forma".into(),
                            start,
                            end,
                            ..range()
                        });
                        links += 1;
                    }
                }
                origin = StyleOrigin::Token {
                    name: name.into(),
                    binding: Box::new(origin),
                    links: chain,
                };
            }
        }
        let selection = (x & 64 != 0).then(|| SelectedDeclaration {
            candidates: vec![range(), range()],
            winner: if x & 8 == 0 {
                None
            } else {
                Some((x & 1) as usize)
            },
            inputs: vec![
                SelectionInput::Condition {
                    value: x & 1 != 0,
                    reads: vec![name.into()],
                },
                SelectionInput::State {
                    name: name.into(),
                    value: x & 2 != 0,
                    reads: vec![],
                },
                SelectionInput::Mode {
                    axis: "axis".into(),
                    value: name.into(),
                },
            ],
        });
        let rows = vec![StyleValue {
            node: x,
            property: name.into(),
            value: name.into(),
            origin,
            selection,
        }];
        let data = trace::project(&rows, app, None).unwrap();
        let n = ffi::ses_style_read(&data, &mut dst).unwrap();
        let expected = text(&rows, app);
        assert_eq!(trace::render(&rows, app, 7), expected, "case {i}");
        let actual = if n >= 0 {
            Ok(std::str::from_utf8(&dst[..n as usize]).unwrap())
        } else {
            assert!(n == -3 || n == -4, "case {i} code {n} {rows:?}");
            let size = ffi::ses_inspect_trace_error(n, &mut dst).unwrap();
            Err(std::str::from_utf8(&dst[..size as usize]).unwrap())
        };
        assert_eq!(
            actual,
            expected
                .as_ref()
                .map(|v| v.as_str())
                .map_err(|e| e.as_str()),
            "case {i} seed {x} {rows:?}"
        );
        if let Ok(answer) = actual {
            if answer.contains(" when") {
                conditions += 1;
            }
        } else {
            refusals += 1;
            if n == -3 {
                invalid_ranges += 1;
            } else {
                missing_names += 1;
            }
        }
        seen += 1;
    }
    println!(
        "{}",
        json!({"cases":seen,"links":links,"omitted":omitted,"default":defaults,"refusals":refusals,"invalid_ranges":invalid_ranges,"missing_names":missing_names,"condition_texts":conditions,"base_cases":stats})
    );
}

fn generated_pretty() {
    use exact_studio::api::{Code, Said};
    let mut dst = [0; 4096];
    for (code, id) in [
        (Code::Unknown, ids::STUDIO_UNKNOWN),
        (Code::Declared, ids::STUDIO_DECLARED),
        (Code::NoHost, ids::STUDIO_NO_HOST),
        (Code::LiveBound, ids::STUDIO_LIVE_BOUND),
        (Code::NotReproduced, ids::STUDIO_NOT_REPRODUCED),
        (Code::Edit, ids::STUDIO_EDIT),
    ] {
        let n = ffi::ses_inspect_board_id(code as u32, &mut dst).unwrap();
        assert_eq!(&dst[..n as usize], id.name.as_bytes());
    }
    let mut x = 0xd2054103u32;
    let mut seen = 0;
    for i in 0..std::env::args()
        .nth(2)
        .map_or(1_000_000, |s| s.parse().unwrap())
    {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        let values = ["", "🦉", "\\\":,]{}[", "\\\\", "a\n\0b", "π"];
        let word = values[x as usize % values.len()];
        let said = Said::Ticked {
            started: vec![word.to_owned(); (x as usize >> 4) % 4],
            finished: vec![x.to_string()],
            running: x as usize,
        };
        let (src, expected) = if x & 1 == 0 {
            (
                serde_json::to_vec(&said).unwrap(),
                serde_json::to_string_pretty(&said).unwrap() + "\n",
            )
        } else {
            let value = json!([{"node":x, "place":{"file":word,"position":[1,2,x],"extra":{}}}]);
            (
                serde_json::to_vec(&value).unwrap(),
                serde_json::to_string_pretty(&value).unwrap(),
            )
        };
        assert_eq!(parts::pretty(&src, x & 1 == 0, 7).unwrap(), expected);
        let n = ffi::ses_inspect_pretty(&src, x & 1 == 0, &mut dst).unwrap();
        assert!(
            n >= 0 && &dst[..n as usize] == expected.as_bytes(),
            "case {i} {src:?}"
        );
        seen += 1;
    }
    println!("{seen}");
}
