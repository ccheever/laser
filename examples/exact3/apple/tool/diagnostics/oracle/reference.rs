use exact_apple_tool::Failure;
use exact_diag::{ids, Class};
use serde_json::json;

fn main() {
    typed_vectors();
    failure_vectors();
    outcome_vectors();
    command_vectors();
    process_vectors();
    artifact_paths();
    warning_envelope();
    // Padding boundaries of SHA-256 (55, 56, 63, 64 bytes), and above 64 KiB.
    for n in [55, 56, 63, 64, 119, 120, 127, 128, 65535, 65536] {
        let path = exact_apple_tool::root().join("target/diagnostic-artifact");
        std::fs::write(&path, vec![b'a'; n]).unwrap();
        let a = exact_apple_tool::artifact(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        println!("{}", json!(["artifact_repeat", n, a]));
    }
    request_vectors();
    let error = contract::compile("not a component").unwrap_err();
    for (tag, failure) in [
        Failure::usage(ids::CLI_UNKNOWN_FLAG, "unknown option"),
        Failure::environment("no iOS runtime"),
        Failure::finding("label has no ink", &["cargo", "test"]),
        Failure::Admission(vec![]),
        Failure::from("unreadable product"),
        Failure::Compile(Box::new(error)),
    ]
    .into_iter()
    .enumerate()
    {
        let rank = match failure.class() {
            Class::Finding => 1,
            Class::Usage => 2,
            Class::Environment => 3,
            Class::Internal => 4,
        };
        println!("{}", json!(["class", tag, rank]));
    }
}
fn vector(mode: u32, input: impl serde::Serialize, output: impl serde::Serialize) {
    println!(
        "{}",
        json!([
            "io",
            mode,
            serde_json::to_string(&input).unwrap(),
            serde_json::to_string(&output).unwrap()
        ])
    );
}

fn failure_vectors() {
    use exact_apple_tool::failure::check_failed;
    use exact_diag::Range;
    let argv = vec!["exact".to_owned(), "a \"quote\"".into(), "".into()];
    let rerun = ["cargo", "test"];
    let make = |tag| match tag {
        0 => Failure::usage(ids::CLI_UNKNOWN_FLAG, "unknown option"),
        1 => Failure::environment("no iOS runtime"),
        2 => Failure::Findings(vec![
            check_failed("first", &rerun),
            check_failed("second", &rerun),
        ]),
        3 => Failure::Admission(vec![
            check_failed("a\nb", &rerun).range(Range::in_text("路径", "a\néλ", 4, 6)),
            check_failed("next", &rerun),
        ]),
        4 => Failure::from("unreadable product"),
        _ => Failure::Compile(Box::new(contract::compile("not a component").unwrap_err())),
    };
    for tag in 0..6 {
        let f = make(tag);
        let input = match &f {
            Failure::Usage(id, m) => {
                serde_json::to_string(&(m, &argv, id.name, id.class, id.severity))
            }
            Failure::Environment(m) | Failure::Internal(m) => serde_json::to_string(&(m, &argv)),
            Failure::Findings(ds) | Failure::Admission(ds) => serde_json::to_string(&(ds, &argv)),
            Failure::Compile(e) => serde_json::to_string(&(format!("{e:?}"), &argv)),
        }
        .unwrap();
        println!(
            "{}",
            json!([
                "io",
                tag + 10,
                input,
                serde_json::to_string(&f.to_string()).unwrap()
            ])
        );
        println!(
            "{}",
            json!([
                "io",
                tag,
                input,
                serde_json::to_string(&f.outcome_of(argv.clone()).findings).unwrap()
            ])
        );
    }
    for d in [vec![], vec![check_failed("label has no ink", &rerun)]] {
        vector(2, (&d, &argv), &d);
        vector(13, (&d, &argv), Failure::Admission(d.clone()).to_string());
    }
    for message in ["label has no ink","","α\0🍏\n\t\r\\\"","session id needs 1..40 ASCII letters, digits or hyphens",
        "UIKit cannot present [(0, \"overflow_wrap\")]; remove those styles or add their scene and applier translation"] {
        vector(6,(message,&rerun),check_failed(message,&rerun));
        vector(4,(message,&argv),Failure::from(message).outcome_of(argv.clone()).findings);
    }
    let errors = vec![
        contract::compile("broken").unwrap_err(),
        contract::compile("!").unwrap_err(),
    ];
    let texts = errors.iter().map(ToString::to_string).collect::<Vec<_>>();
    vector(
        7,
        (texts, rerun),
        Failure::compilation_refusals(errors, &rerun)
            .outcome()
            .findings,
    );
    vector(
        7,
        (Vec::<String>::new(), rerun),
        Failure::compilation_refusals(vec![], &rerun)
            .outcome()
            .findings,
    );
    let mut seed = 729381u32;
    for _ in 0..12 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let text = format!("report {seed} 🧭");
        vector(
            1,
            (&text, &argv),
            Failure::environment(&text)
                .outcome_of(argv.clone())
                .findings,
        );
    }
}

fn outcome_vectors() {
    use exact_apple_tool::{envelope_of, qualification_outcome, SUITE};
    use exact_op::Artifact;
    use std::time::Instant;
    vector(20, [0], SUITE);
    for evidence in [
        json!({"cases":[{"name":"url","pass":false,"error":"no delivery"}]}),
        json!({"cases":[null,{"pass":1},{"pass":false},{"pass":true},{"pass":false,"name":0,"error":"x\t🍏"}],"unqualified":[1,2,3]}),
        json!({"unqualified":[0,1,2,3,4,5,6,7,8,9,10],"cases":"bad"}),
        json!({"cases":[],"unqualified":false}),
        json!({"unqualified":{"a":1,"b":2},"cases":[{"name":"n","pass":false,"error":5},{"name":["x"],"pass":false,"error":"e"}]}),
        json!(null),
    ] {
        let artifact = Artifact {
            path: "tree.json".into(),
            revision: "sha256:test".into(),
            bytes: 19,
        };
        let o = qualification_outcome(evidence.clone(), vec![artifact.clone()]);
        vector(
            21,
            (evidence, [artifact]),
            (&o.result, &o.text, &o.findings, &o.next, &o.artifacts),
        );
        let argv = vec!["tool".to_owned(), "test".to_owned()];
        let input = serde_json::to_value((&o.result, &o.text)).unwrap();
        let f = o.findings.clone();
        let n = o.next.clone();
        let a = o.artifacts.clone();
        let mut e = envelope_of("test", argv.clone(), Instant::now(), Ok(o));
        e.receipt.elapsed_ms = 1032;
        vector(
            22,
            (
                "test",
                &input[0],
                &input[1],
                f,
                n,
                a,
                (argv, &e.receipt.version, e.receipt.elapsed_ms),
            ),
            &e,
        );
    }
}

// A warning alone leaves the exit code at zero: envelopes are not strict.
fn warning_envelope() {
    use exact_apple_tool::envelope_of;
    use std::time::Instant;
    let mut warning = exact_apple_tool::failure::check_failed("soft limit", &["run"]);
    warning.severity = exact_diag::Severity::Warning;
    let mut o = exact_op::Outcome::new(json!({"ok":true}), "warned");
    o.findings = vec![warning];
    let argv = vec!["tool".to_owned(), "test".to_owned()];
    let input = serde_json::to_value((&o.result, &o.text)).unwrap();
    let f = o.findings.clone();
    let mut e = envelope_of("test", argv.clone(), Instant::now(), Ok(o));
    e.receipt.elapsed_ms = 7;
    assert_eq!(e.exit_code, 0);
    vector(
        22,
        (
            "test",
            &input[0],
            &input[1],
            f,
            Vec::<exact_op::Next>::new(),
            Vec::<exact_op::Artifact>::new(),
            (argv, &e.receipt.version, e.receipt.elapsed_ms),
        ),
        &e,
    );
}

#[allow(dead_code)]
mod program {
    include!("../src/main.rs");

    pub fn app(s: &str) -> serde_json::Value {
        match parse_app_target(s) {
            Ok(AppTarget::Named(n)) => serde_json::json!([n, null]),
            Ok(AppTarget::Path(n, p)) => serde_json::json!([n, p]),
            Err(Failure::Usage(id, m)) => serde_json::json!([id.name, m]),
            _ => panic!(),
        }
    }
    pub fn refusal(a: &[String]) -> (&'static str, String) {
        match operation(a).unwrap_err() {
            Failure::Usage(id, m) => (id.name, m),
            e => panic!("{e:?}"),
        }
    }
}

fn command_vectors() {
    let cases: Vec<Vec<String>> =
        serde_json::from_str(include_str!("diagnostic_args.json")).unwrap();
    for a in cases {
        let refusal = program::refusal(&a);
        if let Some(cmd) = exact_apple_tool::launch::Command::of(&a) {
            vector(30, &a, [cmd.verb()]);
            vector(
                0,
                (&refusal.1, cmd.template(), refusal.0, "usage", "error"),
                Failure::usage(
                    exact_diag::catalog::find(refusal.0).unwrap().id,
                    refusal.1.clone(),
                )
                .outcome_of(cmd.template().into_iter().map(String::from).collect())
                .findings,
            );
        } else if a.iter().any(|s| s == "reference")
            && a.iter().any(|s| s == "core" || s == "core-seed")
        {
            let arm = if a.iter().any(|s| s == "core") {
                "build_core"
            } else {
                "build_core_seed"
            };
            vector(
                30,
                &a,
                json!([arm, 4 + u32::from(a[1] == "simulator"), null, null]),
            );
            vector(14, [&refusal.1], &refusal.1);
        } else {
            vector(30, &a, refusal);
        }
    }
    for s in [
        "plant-life",
        "apps/plant-life/app.contract",
        "",
        " \t ",
        "  🧭\t",
        "a..",
        "/foo.contract",
        "a//./file.contract",
        "../a.contract",
        "a/../x.contract",
        "a\\b",
        "x/y",
        " .contract ",
        "\u{3000}A ",
        "/x/b.contract",
    ] {
        vector(31, [s], program::app(s));
    }
    for args in [
        &["build", "device", "core", "tier2"][..],
        &["build", "device", "core-seed", "tier2"],
        &[
            "build",
            "device",
            "--app",
            "hello",
            "core",
            "tier2",
            "reference",
        ],
        &["test", "simulator", "reference"],
        &["test", "device"],
        &["prebuild", "host", "development"],
        &["build", "device", "foo\nbar"],
    ] {
        let a = exact_apple_tool::strings(args);
        vector(30, &a, program::refusal(&a));
    }
}

fn process_vectors() {
    use exact_apple_tool::{artifact, root, run, sdk_tool, strings, swift_module_cache};
    use std::process::Command;
    for (mode, program, args) in [
        (40, "exact-no-such-tool", vec![]),
        (40, "/usr/bin/false", vec![]),
        (41, "/usr/bin/false", vec![]),
        (41, "exact-no-such-tool", vec![]),
        (40, "/bin/sh", vec!["-c", "printf '  hello  \\n'"]),
        (40, "/bin/sh", vec!["-c", "printf '  \\n'"]),
        (40, "/bin/sh", vec!["-c", "printf ' 🚀  🧭\u{3000}'"]),
        (
            40,
            "/bin/sh",
            vec!["-c", "printf 'out'; printf 'err' >&2; exit 7"],
        ),
        (40, "/bin/sh", vec!["-c", "printf '\\377x\\342\\202'"]),
    ] {
        let args = strings(&args);
        let (status, stdout, stderr, error, ok) = match Command::new(program)
            .args(&args)
            .current_dir(root())
            .output()
        {
            Ok(o) => (
                o.status.to_string(),
                String::from_utf8_lossy(&o.stdout).into_owned(),
                String::from_utf8_lossy(&o.stderr).into_owned(),
                None,
                o.status.success(),
            ),
            Err(e) => (
                String::new(),
                String::new(),
                String::new(),
                Some(e.to_string()),
                false,
            ),
        };
        let result = if mode == 41 {
            sdk_tool(program, &args)
        } else {
            run(program, &args)
        };
        let answer = match result {
            Ok(s) => (0, s),
            Err(Failure::Internal(s)) => (4, s),
            Err(Failure::Environment(s)) => (3, s),
            _ => unreachable!(),
        };
        vector(
            mode,
            (program, &args, status, stdout, stderr, error, ok),
            answer,
        );
        vector(44, (&args,), &args);
    }
    for pid in [i32::MAX - 1, 1, 0, -1, i32::MIN] {
        vector(
            43,
            [pid],
            ("/bin/kill", strings(&["-TERM", &pid.to_string()])),
        );
    }
    for raw in [
        vec![],
        vec![0xff],
        vec![0xe2, 0x82],
        vec![0xe0, 0x80, 0x81],
        vec![0xf4, 0x90, b'x'],
        vec![0xc3, 0xa9, 0xf0, 0x9f, 0x9a, 0x80],
    ] {
        println!("{}", json!(["lossy", raw, String::from_utf8_lossy(&raw)]));
    }
    for path in ["", "local", "local/", "out dir"] {
        let cache = swift_module_cache(std::path::Path::new(path));
        println!("{}", json!(["cache", path, null, cache]));
        for args in [vec![], vec!["one", "two"]] {
            let mut v = args.clone();
            v.extend(["-module-cache-path", cache.to_str().unwrap()]);
            vector(45, (&args, &cache), v);
        }
    }
    for size in [0, 1, 55, 56, 63, 64, 65, 128] {
        let data = (0..size).map(|i| (i * 31) as u8).collect::<Vec<_>>();
        let path = root().join("target/diagnostic-artifact");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &data).unwrap();
        let a = artifact(&path).unwrap();
        println!("{}", json!(["artifact", data, a]));
        let base = root();
        let alternate = base
            .parent()
            .unwrap()
            .join(".")
            .join(base.file_name().unwrap())
            .join("target/diagnostic-artifact");
        assert_eq!(artifact(&alternate).unwrap(), a);
        std::fs::remove_file(path).unwrap();
    }
}

fn artifact_paths() {
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt, path::Path};
    let cases: &[(&[u8], &[u8])] = &[
        (b"/a/b", b"/a//b/xy"),
        (b"/a/b", b"/./a/./b//a/./b/./"),
        (b"/a/b", b"/a/b2/x"),
        (b"/a/b", b"/a/c/x"),
        (b"/a/b", b"/a"),
        (b"/a", b"/a/.//a/./b/"),
        (b"/a", b"/a/b/../c/."),
        (b"/", b"///./a/"),
        (b"", b"./a///"),
        (b"", b"//a///"),
        (b"", b"././"),
        (b"", b"/./"),
        (b".", b"a"),
        (b".", b"./a///"),
        (b"a/", b"a"),
        (b"a", b"a/.hidden"),
        (b"/a", b"/b/./"),
        (b"", b"a///.//"),
        (b"", b"//"),
        (b"", b"././a/./"),
        (b"/a", b"/a/../x"),
        (b"/a//b/.", b"/a/b/./xyz"),
        (b"/a", b"/a/\xff/a\xfe"),
        (b"/\xff", b"/\xff/\xc3\xa9"),
        (b"/\xff", b"/\xfe/\xc3\xa9"),
        (b"abc", b""),
        (b"", b""),
    ];
    for &(root, path) in cases {
        let p = Path::new(OsStr::from_bytes(path));
        let r = Path::new(OsStr::from_bytes(root));
        let expected = p.strip_prefix(r).unwrap_or(p).display().to_string();
        println!("{}", json!(["artifact_path", root, path, expected]));
    }
}

fn request_vectors() {
    use exact_apple_tool::{build_request, launch::Command, root, test_request};
    use exact_op::Request;
    for (mode, verb) in [(50, "build"), (51, "test")] {
        for (host, target) in [
            (None, None),
            (Some("macos"), Some("bad")),
            (Some("ios"), Some("world")),
            (Some("ios"), Some("")),
        ] {
            let req = Request {
                verb,
                host,
                target: target.map(String::from),
                flags: Default::default(),
                args: Default::default(),
                argv: vec![],
                cwd: root(),
            };
            let outcome = if mode == 50 {
                build_request(&req)
            } else {
                test_request(&req)
            };
            let f = &outcome.findings[0];
            vector(mode, (host, target, &req.flags), (&f.id, &f.message));
        }
    }
    for args in [
        vec![],
        vec!["test"],
        vec!["build", "launch", "stage"],
        vec!["stage", "secret"],
        vec!["launch", "secret"],
    ] {
        let orig = std::iter::once("tool")
            .chain(args.iter().copied())
            .collect::<Vec<_>>();
        let owned = exact_apple_tool::strings(&args);
        if let Some(c) = Command::of(&owned) {
            vector(32, (&args, &orig), (c.verb(), c.template()));
        } else {
            vector(
                32,
                (&args, &orig),
                (args.first().copied().unwrap_or("build"), &orig),
            );
        }
    }
    for v in [
        json!({"lines":[1,"a",null,"","x\n"]}),
        json!({}),
        json!({"lines":"bad"}),
    ] {
        let lines = v["lines"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|l| l.as_str())
            .collect::<Vec<_>>();
        vector(33, (&v,), lines);
    }
    for s in [
        "a\"/b",
        "a\n/b",
        "wow\u{0301}/x",
        "\0/\u{200b}",
        "a/b\x7f",
        "a/🧭",
        "a/\x08",
        "é/\r\t\\x",
        // Accepted names: a single dot, a tab and a quote are not refused.
        "a.b",
        "v1.2.3",
        "a\tb",
        "q\"x",
        "line\nbreak",
    ] {
        vector(31, [s], program::app(s));
    }
    let evidence = json!({"cases":{"hidden":{"pass":false}}});
    let o = exact_apple_tool::qualification_outcome(evidence.clone(), vec![]);
    vector(
        21,
        (evidence, Vec::<String>::new()),
        (o.result, o.text, o.findings, o.next, o.artifacts),
    );
}

mod typed {
    include!("diagnostic_fields.inc");
}

fn typed_vectors() {
    use exact_apple_tool::failure::{check_failed, CHECK_FAILED, ENVIRONMENT};
    use exact_diag::{Diagnostic, Range};
    use std::{ffi::OsString, os::unix::ffi::OsStringExt, path::PathBuf};
    let mut e = contract::compile("not a component").unwrap_err();
    let mut rows = vec![e.clone()];
    e.pass = "warning";
    e.id = "typed·refusal".into();
    e.message = "quoted \"\t\0\\\n\r\u{301}\u{7f}終".into();
    e.span.line = 0;
    e.span.col = u32::MAX;
    e.file =
        Some(PathBuf::from(OsString::from_vec(b"/x/\xff/\xc3\xa9".to_vec())).into_boxed_path());
    e.related = vec![
        contract::RelatedLocation {
            span: e.span,
            file: None,
            note: "source\n\u{200b}".into(),
        },
        contract::RelatedLocation {
            span: e.span,
            file: Some("é/path".into()),
            note: "duplicate".into(),
        },
    ]
    .into_boxed_slice();
    rows.push(e);
    // An empty id and message: both span guards at their equal ends.
    let mut blank = rows[0].clone();
    blank.id = "".into();
    blank.message = "".into();
    rows.push(blank);
    let argv = vec![String::from("run")];
    let emit = |tag: u32, id: &str, rank: u32, level: u32, m: &str, d: Diagnostic, title: &str| {
        println!(
            "{}",
            json!([
                "packet",
                tag,
                id,
                rank,
                level,
                m,
                [d.id, d.message, d.lost, d.fixes[0].title, d.doc, title],
                d.class as u32 + 1,
                d.severity as u32
            ])
        );
    };
    for e in rows {
        let (s, w) = typed::compile_fields(&e);
        for debug in [true, false] {
            let msg = if debug {
                format!("{e:?}")
            } else {
                e.to_string()
            };
            println!("{}", json!(["compile", s, w, debug, msg]));
            let (tag, f, title) = if debug {
                (5, Failure::Compile(Box::new(e.clone())), "")
            } else {
                (
                    7,
                    Failure::compilation_refusals(vec![e.clone()], &["run"]),
                    CHECK_FAILED.title,
                )
            };
            emit(
                tag,
                "",
                0,
                0,
                &msg,
                f.outcome_of(argv.clone()).findings.remove(0),
                title,
            );
        }
    }
    for msg in ["", "a\n\"β"] {
        let mut id = ids::CLI_UNKNOWN_FLAG;
        for class in [
            Class::Finding,
            Class::Usage,
            Class::Environment,
            Class::Internal,
        ] {
            id.class = class;
            for severity in [exact_diag::Severity::Error, exact_diag::Severity::Warning] {
                id.severity = severity;
                emit(
                    0,
                    id.name,
                    class as u32 + 1,
                    severity as u32,
                    msg,
                    Failure::usage(id, msg)
                        .outcome_of(argv.clone())
                        .findings
                        .remove(0),
                    "",
                );
            }
        }
        emit(
            1,
            "",
            0,
            0,
            msg,
            Failure::environment(msg)
                .outcome_of(argv.clone())
                .findings
                .remove(0),
            ENVIRONMENT.title,
        );
        emit(
            4,
            "",
            0,
            0,
            msg,
            Failure::from(msg)
                .outcome_of(argv.clone())
                .findings
                .remove(0),
            "",
        );
        let one = check_failed(msg, &["run"]);
        emit(6, "", 0, 0, msg, one.clone(), CHECK_FAILED.title);
        let ranged = one.clone().range(Range::in_text("🎲", "x\n2", 2, 3));
        for ds in [
            vec![],
            vec![one.clone()],
            vec![ranged.clone(), one.clone(), ranged.clone()],
        ] {
            let (s, w) = typed::list_fields(&ds);
            for (tag, f) in [
                (2, Failure::Findings(ds.clone())),
                (3, Failure::Admission(ds.clone())),
            ] {
                println!(
                    "{}",
                    json!([
                        "list",
                        tag,
                        s,
                        w,
                        f.to_string(),
                        f.outcome_of(argv.clone()).findings.len()
                    ])
                );
            }
        }
    }
}
