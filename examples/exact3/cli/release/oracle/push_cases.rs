#![allow(dead_code, unused_imports)]
use exact_delivery::EvolutionManifest;
use exact_diag::{Applicability, Diagnostic, Fix};
use exact_op::{Arg, Outcome, Request};
use serde_json::{json, Value};
use std::{fs, hint::black_box, path::Path};

mod bridge {
    pub mod library {
        include!(env!("XCLI_BINDINGS"));
    }
}
mod parse;
use crate::{bridge::library as k, parse::Reader};
include!("push.rs");

fn prepare() -> Vec<Request> {
    let dir = Path::new("push-input");
    fs::create_dir_all(dir).unwrap();
    fn range(min: u32, written: u32) -> Value {
        json!({"min_reader_version":min,"written_version":written})
    }
    fn state(lo: u32, hi: u32) -> Value {
        json!({"collections":{},"byte_store":range(lo,hi)})
    }
    let mut docs = vec![
        state(1, 1),
        state(1, 2),
        state(0, 1),
        state(4, 3),
        state(1, u32::MAX),
    ];
    for r in [range(1, 1), range(1, 2), range(0, 0)] {
        let mut doc = state(1, 1);
        doc["game_save"] = r;
        docs.push(doc);
    }
    for state_id in 0..9 {
        let mut doc = state(1, 1);
        let name = if state_id == 8 { "a\n\"ß🐾" } else { "Cart" };
        let mut row =
            json!({"sourced":state_id==2||state_id==8,"shape_digest":23,"shape":range(1,1)});
        match state_id {
            1 => row["shape"] = range(1, 2),
            2 => row["shape_digest"] = json!(u64::MAX),
            3 => row["shape"] = range(0, 1),
            4 => row["outbox_ops"] = range(1, 1),
            5 => row["outbox_ops"] = range(1, 2),
            6 => row["outbox_ops"] = range(0, 1),
            7 => row["shape_digest"] = json!(22),
            _ => {}
        }
        doc["collections"][name] = row;
        docs.push(doc);
    }
    let native = json!({"target":"ios","surface":{"artifact_kind":"main-executable","artifact_id":"app.shop","entries":[],
        "surface_digest":"4f53cda18c2baa0c0354bb5f9a3ecbe5ed12ab4d8e11ba873c2f11161202b945"},"grants":[],"implementations":{}});
    for i in 0..7 {
        let mut v = native.clone();
        match i {
            1 => v["target"] = json!("macos"),
            2 => v["target"] = json!("web"),
            3 => v["protocol_routes"] = json!({"app":"shop"}),
            4 => v["swift_pins"] = json!({"X":"v2"}),
            5 => v["surface"]["artifact_id"] = json!("another"),
            6 => v["implementations"] = json!({"local/a":"changed"}),
            _ => {}
        }
        docs.push(v)
    }
    let file = |i| format!("record{i}.json");
    for (i, v) in docs.iter().enumerate() {
        fs::write(dir.join(file(i)), v.to_string()).unwrap();
        assert!(push_read(&dir.join(file(i))).is_ok(), "{i} {v}");
    }
    fs::write(dir.join(file(24)), "{").unwrap();
    fs::write(dir.join(file(25)), "[]").unwrap();
    let mut rows = vec![];
    let mut case = |raw: Option<&str>, check: bool, a: Option<usize>, b: Option<usize>| {
        rows.push(Request {
            verb: "push",
            host: None,
            target: None,
            flags: [("check", check)].into(),
            args: [
                ("profile", raw.map(|s| Arg::String(s.to_string()))),
                ("recovery", a.map(|i| Arg::Path(file(i).into()))),
                ("candidate", b.map(|i| Arg::Path(file(i).into()))),
            ]
            .into(),
            argv: vec![],
            cwd: dir.into(),
        });
    };
    for raw in [
        None,
        Some("app-store"),
        Some("AppStore"),
        Some("APP STORE"),
        Some("Play"),
        Some("ENTERPRISE"),
        Some("app-drop"),
        Some("AppDrop"),
        Some("DiRECT"),
        Some(""),
        Some("direct "),
        Some("n/a"),
        Some("α 😎"),
        Some("A\"\\\n\0"),
        Some("a\u{0301}"),
    ] {
        for check in [false, true] {
            case(raw, check, None, None);
            case(raw, check, Some(0), None);
            case(raw, check, None, Some(0));
            case(raw, check, Some(0), Some(0));
        }
    }
    for (a, b) in [
        (0, 1),
        (1, 0),
        (2, 0),
        (0, 3),
        (0, 4),
        (0, 5),
        (5, 0),
        (5, 6),
        (0, 7),
        (8, 0),
        (8, 9),
        (8, 10),
        (10, 8),
        (11, 0),
        (8, 12),
        (12, 8),
        (12, 13),
        (13, 12),
        (14, 14),
        (15, 8),
        (16, 0),
        (0, 17),
        (17, 0),
        (17, 17),
        (17, 18),
        (19, 19),
        (17, 20),
        (17, 21),
        (17, 22),
        (17, 23),
        (0, 24),
        (24, 0),
        (24, 25),
        (25, 24),
        (26, 26),
        (26, 24),
        (0, 26),
    ] {
        for check in [false, true] {
            case(Some("DirEct"), check, Some(a), Some(b));
        }
    }
    case(Some("\u{3dc77}"), false, None, None);
    case(
        Some("A\u{3cfff}\u{3d000}\u{3fc3f}\u{3fc40}\u{3de90}"),
        true,
        None,
        None,
    );
    rows
}

fn main() {
    let g = exact_cli::grammar();
    let (op, _) =
        exact_cli::parse::parse(&g, &["push".to_string()], &std::env::current_dir().unwrap())
            .unwrap();
    let mut cases = prepare();
    if std::env::args().nth(1).as_deref() == Some("documents") {
        let req = &cases[3];
        let path = req.path("recovery").unwrap();
        let good = fs::read_to_string(&path).unwrap();
        let native = fs::read_to_string(req.cwd.join("record17.json")).unwrap();
        let mut docs = vec![
            String::new(),
            " ".into(),
            "{".into(),
            "{}".into(),
            "[]!".into(),
            "{} {}".into(),
            "null null".into(),
            "1e400".into(),
            "[false,".into(),
            "[]".into(),
            "[false]".into(),
            "[]\n{".into(),
            "[{},[]]".into(),
            "NaN".into(),
            "0".into(),
            format!("{good} trailing"),
            format!("{native} trailing"),
            format!("{good}\n{native}"),
            format!("{native}\n{good}"),
            format!("{good} \n "),
            format!("{native} \t "),
        ];
        for (s, t) in [
            (&good, &native),
            (&native, &good),
            (&good, &good),
            (&native, &native),
        ] {
            docs.push(format!(
                "{},{}",
                s.trim_end_matches('}'),
                t.trim_start_matches('{')
            ));
        }
        for (i, doc) in docs.iter().enumerate() {
            fs::write(&path, doc).unwrap();
            let answer = (op.handler)(req);
            let actual = push(req);
            assert_eq!(
                (
                    &answer.result,
                    &answer.text,
                    &answer.findings,
                    &answer.next,
                    &answer.artifacts
                ),
                (
                    &actual.result,
                    &actual.text,
                    &actual.findings,
                    &actual.next,
                    &actual.artifacts
                ),
                "{i} {doc}"
            );
            println!(
                "{}",
                json!([i, answer.result, answer.text, answer.findings])
            );
        }
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("generated") {
        let mut seed = 0x8b25_3619_7cde_441bu64;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let mut passed = 0;
        let mut profiles = 0;
        for i in 0..1_000_000 {
            let mut name = String::new();
            if i % 3 == 0 {
                let values = [
                    "appstore",
                    "app-store",
                    "app store",
                    "appdrop",
                    "app-drop",
                    "enterprise",
                    "direct",
                    "play",
                ];
                for c in values[next() as usize % values.len()].chars() {
                    name.push(if next() & 1 != 0 {
                        c.to_ascii_uppercase()
                    } else {
                        c
                    })
                }
            } else {
                for _ in 0..next() % 24 {
                    let v = next();
                    let scalar = if v & 1 == 0 {
                        (v >> 5) % 128
                    } else {
                        (v >> 5) % 0x110000
                    };
                    name.push(char::from_u32(scalar as u32).unwrap_or('\u{fffd}'))
                }
            }
            let j = [0, 1, 2, 4, 5, 6][next() as usize % 6];
            let req = &mut cases[j];
            req.args.insert("profile", Some(Arg::String(name)));
            let a = (op.handler)(req);
            let b = push(req);
            if a.findings.is_empty() {
                passed += 1
            }
            if a.findings
                .first()
                .is_some_and(|d| d.id == "cli.argument-malformed")
            {
                profiles += 1
            }
            assert_eq!(
                (a.result, a.text, a.findings, a.next, a.artifacts),
                (b.result, b.text, b.findings, b.next, b.artifacts),
                "{i}"
            );
        }
        println!("1000000 {passed} {profiles}");
        return;
    }
    if let Some(task) = std::env::args().nth(1) {
        let typed = std::env::args().nth(2).unwrap() == "adapter";
        let mut count = 0;
        let start = std::time::Instant::now();
        for _ in 0..16 {
            for req in &cases {
                if (task == "profile")
                    != (req.path("recovery").is_none() || req.path("candidate").is_none())
                {
                    continue;
                }
                if typed {
                    black_box(push(black_box(req)));
                } else {
                    black_box((op.handler)(black_box(req)));
                }
                count += 1;
            }
        }
        println!("{} {count}", start.elapsed().as_nanos());
        return;
    }
    for (i, req) in cases.into_iter().enumerate() {
        let reference = (op.handler)(&req);
        let mut steps = vec![];
        let actual = push_driver(&req, |info, errors, data, op| {
            steps.push(json!([info, errors, data, op]))
        });
        let input = json!([
            req.string("profile"),
            req.path("recovery"),
            req.path("candidate")
        ]);
        assert_eq!(
            (
                &actual.result,
                &actual.text,
                &actual.findings,
                &actual.next,
                &actual.artifacts
            ),
            (
                &reference.result,
                &reference.text,
                &reference.findings,
                &reference.next,
                &reference.artifacts
            ),
            "{i} {input}"
        );
        println!(
            "{}",
            json!([
                input,
                steps,
                reference.result,
                reference.text,
                reference.findings
            ])
        );
    }
}
