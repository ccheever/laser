pub(super) fn probe(cwd: &Path) {
    for warning in [false, true] {
        for id in [
            "lower-termination-bound",
            "lower-control-unnamed",
            "analyze-read-after-assign",
            "lower-control-image-unnamed",
            "lower-press-not-control",
            "misc",
            "",
        ] {
            let error = contract::CompileError {
                pass: if warning { "warning" } else { "check" },
                id: id.into(),
                message: "message".into(),
                span: contract_syntax::Span::point(1, 1),
                file: None,
                related: Box::new([]),
            };
            println!(
                "{}",
                json!(["id", id, error.is_warning(), diag_id_for(&error).name])
            );
        }
    }
    for bytes in [
        b"".as_slice(),
        b"ok",
        b"too",
        b"\xff",
        b"a\xe2",
        b"\xe2\x80",
        b"a\xf0\x90\x80x",
        b"\xe2\x80x",
        "彩".as_bytes(),
    ] {
        for limit in [0, 2, bytes.len(), usize::MAX] {
            let out = match read_bounded_stdin(bytes, limit) {
                Ok(s) => json!([s, null]),
                Err(e) => json!([null, e.to_string()]),
            };
            println!("{}", json!(["read", bytes, limit, out]));
        }
    }
    for n in [65535, 65536, 65537, 16777216, 16777217] {
        let data = vec![b' '; n];
        let result = read_bounded_stdin(&data[..], MAX_CHECK_STDIN_BYTES)
            .map(|s| s.len())
            .map_err(|e| e.to_string());
        println!("{}", json!(["large", n, result]));
    }
    let set = |raw: &str| {
        let result = match overlays::read(cwd, raw.as_bytes()) {
            Ok(session) => json!([
                "a.contract",
                "b.contract",
                "via.contract",
                ".x.contract",
                "é.contract",
                "/x.contract"
            ]
            .map(|n| session.contract_overlay(&cwd.join(n)))),
            Err(e) => json!(e),
        };
        println!("{}", json!(["overlay", raw, result]));
    };
    for path in [
        "a.contract",
        "a.contract/.",
        "a.contract/",
        "./a.contract",
        "b.contract",
        "via.contract",
        "é.contract",
        "/x.contract",
        "x.contract/end",
        "name.",
        "",
        ".contract",
        ".x.contract",
        "X.CONTRACT",
    ] {
        let a = json!({"path":path,"source":"once 💡"});
        set(&json!({"buffers":[a]}).to_string());
        set(&json!({"buffers":[a,{"path":"a.contract","source":"twice"}]}).to_string());
        set(&json!([[[path, "as array"]]]).to_string());
    }
    for s in [
        "",
        "{}",
        "null",
        "[]",
        "{\"buffers\":[]}",
        "{\"buffers\": [],\"x\":0}",
        "{\"buffers\":[{}]}",
        "{\"buffers\":[{\"path\":\"x\"}]}",
        r#"{"buffers":[{"source":"a","path":"a.contract","more":"x"}]}"#,
        r#"{"buffers":[{"path":"a.contract","path":"b.contract","source":"x"}]}"#,
        r#"{"buffers":[{"source":"a","path":"a.contract"},{"source":"b","path":"b.contract"}]}"#,
        r#"{"buff\u0065rs":[{"so\u0075rce":"a\n","path":"a.contract"}]}"#,
        r#"{"buffers":[{"path":"a.contract","sourcx":"a"}]}"#,
        r#"{"buffers":[]}x"#,
        r#"{"buffers":[{"source":"a","source":"b"}]}"#,
        r#"0 []"#,
    ] {
        set(s);
    }
}

pub(super) fn time_input(cwd: &Path, task: &str) {
    use std::hint::black_box;
    use std::time::{Duration, Instant};
    let mut elapsed = Duration::ZERO;
    let repeat = match task {
        "stdin" => 64,
        "buffers" | "invalid" => 32,
        _ => unreachable!(),
    };
    let source = "  view\n    text \"🌎\"\n".repeat(4096);
    let raw = json!({"buffers":(0..8).map(|i|json!({
        "path":format!("{i}.contract"), "source":&source[..source.len()/16]
    })).collect::<Vec<_>>()})
    .to_string();
    let bad = format!("{raw}.");
    for _ in 0..repeat {
        if task == "stdin" {
            let input = black_box(source.as_bytes());
            let start = Instant::now();
            let result = black_box(read_bounded_stdin(input, MAX_CHECK_STDIN_BYTES));
            elapsed += start.elapsed();
            assert_eq!(result.unwrap(), source);
        } else {
            let input = black_box(if task == "buffers" {
                raw.as_bytes()
            } else {
                bad.as_bytes()
            });
            let start = Instant::now();
            let result = black_box(overlays::read(cwd, input));
            elapsed += start.elapsed();
            if task == "buffers" {
                let session = result.unwrap();
                for i in 0..8 {
                    let path = cwd.join(format!("{i}.contract"));
                    assert_eq!(
                        session.contract_overlay(&path),
                        Some(&source[..source.len() / 16])
                    );
                }
            } else {
                assert!(result
                    .err()
                    .unwrap()
                    .starts_with("Invalid Contract buffer set: trailing characters"));
            }
        }
    }
    println!("{} {repeat}", elapsed.as_nanos());
}
