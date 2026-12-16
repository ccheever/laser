// Compiled as a test-only child of provenance in a scratch copy.
use super::*;
use serde_json::{json, Value};
use std::os::unix::ffi::OsStrExt;

#[test]
fn web_records_harvest() {
    let mut cases: Vec<Value> = Vec::new();
    let mut names = vec![
        b"assets/one.svg".to_vec(),
        b"app.contract".to_vec(),
        br"assets\one.svg".to_vec(),
        vec![],
        vec![0xff, 0x80, b'a', 0xe2, 0x82],
        "💧/é".as_bytes().to_vec(),
    ];
    let mut seed = 41u32;
    for len in 0..24 {
        names.push(
            (0..len)
                .map(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    (seed >> 24) as u8
                })
                .collect(),
        );
    }
    for raw in names {
        let path = Path::new(std::ffi::OsStr::from_bytes(&raw));
        cases.push(json!(["key", raw, key(path)]));
    }
    for text in ["", "\n", "a\r\n🐦é\n\nlast", "a\r\n🐦é\n\nlast\n"] {
        let lines = Lines::new(text);
        let mut spans = Vec::new();
        for line in 0..=6 {
            for col in 0..=text.len() as u32 + 1 {
                for (end, last) in [(line, col + 1), (line + 1, 2), (1, 1)] {
                    let at = [line, col, end, last];
                    let r = lines.range("source", at);
                    spans.push([
                        line,
                        col,
                        end,
                        last,
                        r.start as u32,
                        r.end as u32,
                        r.line as u32,
                        r.column as u32,
                    ]);
                }
            }
        }
        cases.push(json!(["lines", text, spans]));
    }
    use crate::diagnostic as d;
    for (tag, id) in [
        d::STATIC,
        d::REGION_FALLBACK,
        d::REPEATED,
        d::CREDENTIAL_ADDRESS,
        d::INPUT,
        d::URL_CONTINUITY,
        d::IO,
        d::USAGE,
    ]
    .into_iter()
    .enumerate()
    {
        let msg = "é🐦\n\"x\"\u{0}";
        let fix = "one\\two";
        let result = serde_json::to_string(&d::refusal(id, msg, fix)).unwrap();
        cases.push(json!([
            "diagnostic",
            tag,
            id.name,
            id.title,
            msg,
            fix,
            result
        ]));
    }
    for msg in ["", "bad 💧\n\"\\\u{1f}"] {
        cases.push(json!([
            "usage",
            msg,
            env!("CARGO_PKG_VERSION"),
            serde_json::to_string(&d::usage(msg)).unwrap()
        ]));
        cases.push(json!([
            "refusal",
            msg,
            serde_json::to_string(&crate::build_record::refusal(msg)).unwrap()
        ]));
    }
    let dir = tempfile::tempdir().unwrap();
    let app = dir.path();
    let entry = app.join("entry");
    let other = app.join("other");
    std::fs::write(&entry, "ab\n🐦é\nc").unwrap();
    for (pass, id, msg, explicit) in [
        ("app", "app.bad", "/a: /b: fix", false),
        ("app", "app.bad", "/: ", true),
        ("app", "app.none", "no: prefix", false),
        ("app", "x", "/a", false),
        ("parse", "x", "invalid", false),
        (
            "parse",
            "contract-module-target-unsupported",
            "bad module",
            false,
        ),
        ("parse", "x", "invalid", true),
    ] {
        let err = contract::CompileError {
            pass,
            id: id.into(),
            message: msg.into(),
            span: contract_syntax::Span::at(2, 3, 7, 0),
            file: explicit.then(|| other.clone().into_boxed_path()),
            related: Box::new([]),
        };
        let d = d::compiler_refusal(err, &entry, app);
        cases.push(json!([
            "compiler",
            pass,
            id,
            msg,
            explicit,
            serde_json::to_string(&d).unwrap()
        ]));
    }
    // Keep the OS path spelling intact, including a final separator or dot.
    // The test directory prefix is stripped by the implementation under test.
    let fixture = app.join("app");
    std::fs::create_dir_all(fixture.join("sub")).unwrap();
    std::fs::write(fixture.join("entry"), "ab\n🐦é\nc").unwrap();
    std::fs::write(fixture.join("bad"), [0xff]).unwrap();
    std::fs::write(fixture.join("empty"), []).unwrap();
    for (pass, base, path, line, col, stop) in [
        ("app", "app", "app/sub/", 2, 3, 7),
        ("app", "app", "app/sub//", 2, 3, 7),
        ("app", "app", "app/sub/.", 2, 3, 7),
        ("app", "app/.", "app/sub/./", 2, 3, 7),
        ("app", "app/", "app/sub/./f///./", 2, 3, 7),
        ("app", "app", "app/sub/../", 2, 3, 7),
        ("app", "app", "app/.", 2, 3, 7),
        ("app", "app", "app/sub/..//f///", 2, 3, 7),
        ("app", "", "app/sub/f/", 2, 3, 7),
        ("app", "", "app/sub/.", 2, 3, 7),
        ("app", "", "./", 2, 3, 7),
        ("app", "", "//", 2, 3, 7),
        ("app", "", "/./", 2, 3, 7),
        ("app", "other", "app/sub/", 2, 3, 7),
        ("parse", "app", "app/bad", 2, 3, 7),
        ("app", "app", "app/bad", 2, 3, 7),
        ("parse", "app", "app/empty", 2, 3, 7),
        ("parse", "app", "app/entry", 2, u32::MAX, u32::MAX),
        ("parse", "app", "app/entry", 2, 1, u32::MAX - 1),
        (
            "parse",
            "app",
            "app/entry",
            u32::MAX,
            u32::MAX - 1,
            u32::MAX,
        ),
        ("parse", "app", "app/entry", 0, 0, 0),
    ] {
        let local = base.starts_with("app");
        let file = if local {
            app.join(path)
        } else {
            Path::new(path).to_owned()
        };
        let root = if local {
            app.join(base)
        } else {
            Path::new(base).to_owned()
        };
        let read = std::fs::read(&file);
        let err = contract::CompileError {
            pass,
            id: "x".into(),
            message: "/a: b".into(),
            span: contract_syntax::Span::at(line, col, stop, 0),
            file: Some(file.into_boxed_path()),
            related: Box::new([]),
        };
        let d = d::compiler_refusal(err, &entry, &root);
        cases.push(json!([
            "compiler_edge",
            pass,
            base,
            path,
            read.is_ok(),
            read.unwrap_or_default(),
            line,
            col,
            stop,
            serde_json::to_string(&d).unwrap()
        ]));
    }
    for text in ["", "a\n🐦é\nlast", "a\r\n"] {
        for (line, col, stop) in [
            (0, 0, 1),
            (1, 0, 3),
            (2, 3, 5),
            (2, 5, 4),
            (2, 1, 100),
            (3, 3, 99),
            (4, 1, 2),
        ] {
            let at = contract_syntax::Span::at(line, col, stop, 0);
            let result = contract::edits::span_byte_range(text, at)
                .map(|(i, j)| Range::in_text("f", text, i, j));
            cases.push(json!(["binding", text, line, col, stop, result]));
        }
    }
    for (app, file) in [
        ("apps/shop", "apps/shop/views/cart.contract"),
        ("app", "app/sub/"),
        ("app", "app/sub/."),
        ("app", "app/sub///./"),
        ("app", "app/."),
        ("app", "app/sub//f/."),
        ("app", "app/sub/../"),
        ("app", "ap"),
        ("app", "exact:foo//"),
        ("", "/./"),
        ("", ".//"),
        ("", "a/."),
        ("", "./a//b/"),
        ("a", "exact:x"),
        ("a/b", "exact:x"),
        ("a", "a/.x"),
        ("a/b", "a"),
        ("/", "/a"),
        ("apps/a", "apps/ab"),
        ("a/b/", "a//./b//file"),
        ("app", "file"),
        ("apps/x", "other/y"),
        ("a/./b", "a/b"),
        ("a", "a/b"),
        ("", ""),
        ("", "/x"),
        ("/a", "/ab/a"),
    ] {
        let (a, f) = (Path::new(app), Path::new(file));
        cases.push(json!([
            "path",
            app,
            file,
            display(f, a).ok(),
            input(a, f).ok()
        ]));
    }
    for name in [
        "f.forma",
        "x/.forma",
        ".forma",
        "a",
        "a.FORMA",
        "abc.forma/",
    ] {
        let p = app.join(name);
        cases.push(json!([
            "consult",
            name,
            consulted_input(app, &p).unwrap().is_some()
        ]));
    }
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("provenance.json");
    for element in ["/#0", "unknown", "💧"] {
        let err = why(dir.path(), element).unwrap_err();
        cases.push(json!(["why", null, element, err]));
        for version in [1, 2] {
            let data = Provenance {
                version,
                inputs_sha256: "hash".into(),
                elements: BTreeMap::from([
                    ("/#0".into(), Range::in_text("a.contract", "ab", 1, 2)),
                    ("💧".into(), Range::in_text("é\n", "💧", 0, 4)),
                ]),
            };
            let bytes = serde_json::to_string(&data).unwrap();
            std::fs::write(&path, &bytes).unwrap();
            let result = match why(dir.path(), element) {
                Ok(range) => json!(range),
                Err(s) => json!(s),
            };
            cases.push(json!(["why", bytes, element, result]));
        }
        std::fs::remove_file(&path).unwrap();
    }
    for bytes in [
        "",
        "{",
        "{,",
        "{}",
        "{\"version\":1}",
        "{\"version\":1,\"inputs_sha256\":\"\"}",
    ] {
        std::fs::write(&path, bytes).unwrap();
        cases.push(json!([
            "why",
            bytes,
            "x",
            why(dir.path(), "x").unwrap_err()
        ]));
    }
    for data in [
        r#"[1,"",{}]"#,
        r#"[1,"",{"x":["a",0,2,1,1]}]"#,
        r#"{"elements":{"x":{"end":3,"column":1,"file":"a","start":1,"line":1}},"version":1,"inputs_sha256":""}"#,
        r#"{"version":?}"#,
        r#"{"inputs_sha256":"\q"}"#,
        r#"{"version":1e999}"#,
        "{\"inputs_sha256\":\"\u{1}\"}",
        r#"{"inputs_sha256":"\udc00"}"#,
        r#"{"inputs_sha256":"\ud800X"}"#,
        r#"{"version":1,}"#,
        r#"{"version":4294967295,"inputs_sha256":"","elements":{}}"#,
        r#"{"version":1,"inputs_sha256":"","elements":{"xy":{"file":"a","start":0,"end":0,"line":1,"column":1}}}"#,
        r#"{"version":1,"inputs_sha256":"","elements":{"x":{"file":"a","start":0,"end":0,"line":1,"column":1}}}"#,
        r#"{"version":1,"inputs_sha256":"","elements":{"x":{"file":"a","start":0,"end":0,"line":1}}}"#,
        r#"{"version":1,"inputs_sha256":"","elements":{"x":{"file":"a","start":0,"end":0,"column":1}}}"#,
    ] {
        std::fs::write(&path, data).unwrap();
        let reply = match why(dir.path(), "x") {
            Ok(v) => json!(v),
            Err(msg) => json!(msg),
        };
        cases.push(json!(["why", data, "x", reply]));
    }
    crate::build_record::web_records_stage_trace::trace();
    projections(&mut cases);
    crate::build_record::web_records_receipt::vectors(&mut cases);
    for data in [
        "[1",
        "truX",
        r#"{"version":1,"inputs_sha256":"","elements":{"x":{}}}"#,
        "null",
        " \n null  ",
        "true",
        "false",
        "[]",
        "[1]",
        r#"[1,""]"#,
        r#"[1,"",{},1]"#,
        r#"{"version":1,"version":2}"#,
        r#"{"inputs_sha256":"","inputs_sha256":""}"#,
        r#"{"elements":{},"elements":{}}"#,
    ] {
        std::fs::write(&path, data).unwrap();
        cases.push(json!(["why", data, "x", why(dir.path(), "x").unwrap_err()]));
    }
    records_fixture::vectors(&mut cases);
    crate::plan::records_cases(&mut cases);
    // F6. Exercise both neighbours of the exact catalogue ID.
    for id in [
        "contract-module-target-unsupporte",
        "contract-module-target-unsupported",
        "contract-module-target-unsupportedx",
    ] {
        let path = "//app/.x";
        let error = contract::CompileError {
            pass: "",
            id: id.into(),
            message: "/: ".into(),
            span: contract_syntax::Span::at(2, 5, 3, 0),
            file: Some(Path::new(path).into()),
            related: Box::new([]),
        };
        let reply = d::compiler_refusal(error, &entry, Path::new("//app"));
        cases.push(json!([
            "compiler_id",
            id,
            path,
            serde_json::to_string(&reply).unwrap()
        ]));
    }
    crate::build_record::web_records_receipt::product_cases(&mut cases);
    std::fs::write(
        std::env::var("WEB_VECTORS").unwrap(),
        serde_json::to_vec(&cases).unwrap(),
    )
    .unwrap();
}

include!("web_records_fields.rs");

fn projections(cases: &mut Vec<Value>) {
    let out = input(Path::new("root"), Path::new("other")).unwrap_err();
    let missing = read_input(Path::new("missing-input-4d7b"), "x").unwrap_err();
    cases.push(json!([
        "input_error",
        0,
        "other",
        "",
        serde_json::to_string(&out).unwrap()
    ]));
    cases.push(json!([
        "input_error",
        1,
        "x",
        "No such file or directory (os error 2)",
        serde_json::to_string(&missing).unwrap()
    ]));
    use contract_lower::CaptureSites;
    for bit in 0..256 {
        if let Some(style) = exact_kernel_style::StyleId::from_bit(bit) {
            if site_css(style) || bit % 40 == 0 {
                cases.push(json!(["css", bit, site_css(style)]));
            }
        }
    }
    let (_dir,app)=crate::regressions_tests::fixture(
        "component App\n  state busy = true\n  view\n    column\n      button \"Pick\" appearance=\"none\" disabled=busy\n        :disabled\n          opacity=0.5\n      text \"Child\"\n",
    );
    for capture in [
        CaptureSites::Publication { omissions: true },
        CaptureSites::Selection,
    ] {
        let session = matches!(capture, CaptureSites::Selection);
        let (plan, map) =
            contract::SourceMap::compile_path_capturing(&app.app.join("app.contract"), capture)
                .unwrap();
        let projected = crate::plan::Plan::new(&plan);
        let (sites, choices) = sites(&projected, &map.unwrap(), &app.app, session).unwrap();
        for (i, node) in sites.into_iter().enumerate() {
            if i >= projected.nodes.len() {
                break;
            }
            let mut site = node;
            if let Some(m) = site.as_object_mut() {
                m.remove("selections");
            }
            if let Some(m) = site["origins"]["bindings"].as_object() {
                for o in m.values() {
                    cases.push(json!(["origin", o]));
                }
            }
            cases.push(json!(["site", session, i, site]));
            let scope = crate::expr::Scope::default();
            if let Some(s) = selection_expression(&choices, i, &scope).unwrap() {
                cases.push(json!([
                    "expression",
                    fields(&choices, i, &scope).unwrap().unwrap(),
                    s
                ]));
            }
        }
    }
}
