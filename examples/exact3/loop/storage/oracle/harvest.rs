// Compiled as a child of the original private logs module.
#[test]
fn storage_vectors() {
    use serde_json::json;
    let mut vectors = Vec::new();
    let tests = include_str!("log_tests.rs");
    let mut names = vec![String::new(), "copied/foo%2F#é".into(), "%//".into()];
    for item in tests.split('"') {
        if item.starts_with("row-") && item.len() == 7 {
            names.push(item.into());
        }
    }
    let mut seed = 147_u32;
    for _ in 0..16 {
        let mut unit = String::new();
        for _ in 0..(seed % 31) {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            unit.push(['%', '/', 'λ', '0', 'z'][(seed >> 8) as usize % 5]);
        }
        names.push(unit);
    }
    for name in names {
        let command = Command {
            units: vec![name.clone(), "second".into()],
            ..Command::default()
        };
        vectors.push(json!(["name", 1, name, filename(&command)]));
    }
    for check in WORKSPACE {
        let command = Command {
            command: check.into(),
            ..Command::default()
        };
        vectors.push(json!(["name", 0, check, filename(&command)]));
    }
    for status in [
        "failed",
        "timed-out",
        "passed",
        "skipped",
        "awaited",
        "",
        "failed!",
    ] {
        let command = Command {
            status: status.into(),
            ..Command::default()
        };
        vectors.push(json!(["status", status, failed(&command)]));
    }
    let rest = "later case passed\n".repeat(600);
    let mut logs = vec![
        ("".to_owned(), ""),
        ("before deadline\n".into(), ""),
        (format!("comparison refused at fixture line 3\n{rest}"), ""),
        (
            format!("comparison refused during preparation\n{rest}"),
            "build-prepare: ",
        ),
        ("a".repeat(8000), ""),
        ("a".repeat(8001), ""),
        (
            format!(
                "{}: error[E0123] here\n{}\nlast\n{rest}",
                "λ".repeat(300),
                "界".repeat(520)
            ),
            "🚀 ",
        ),
        (
            format!("test x ... FAILED\r\nline2\r\nline3\nline4\n{rest}"),
            "",
        ),
        (format!("test x ... FAILED!\nerror: short\n{rest}"), ""),
        (format!("fatal: {}\n", "a".repeat(8100)), ""),
        (format!("(fail) x\n\n{rest}"), ""),
        (format!("{{\"level\":\"error\"}}\n{rest}"), ""),
        (format!("foo panicked at src/lib.rs:7\n{rest}"), ""),
        (format!("x: error:{}", "z".repeat(7994)), ""),
    ];
    for (log, prefix) in logs.drain(..) {
        vectors.push(json!(["excerpt", log, prefix, failure_log(&log, prefix)]));
    }
    for extra in [0usize, 1, 9, 10, 79, 101, 1000] {
        let mut text = "h".repeat(HEAD - 1);
        text.push('λ');
        text.push_str(&"t".repeat(FILE_LIMIT + extra - text.len()));
        let mut f = tempfile::tempfile().unwrap();
        write_output(&mut f, &text).unwrap();
        f.rewind().unwrap();
        let mut saved = String::new();
        f.read_to_string(&mut saved).unwrap();
        let head = saved.bytes().take_while(|b| *b == b'h').count();
        let tail = saved.bytes().rev().take_while(|b| *b == b't').count();
        vectors.push(json!([
            "window",
            text.len(),
            head,
            &saved[head..saved.len() - tail],
            tail
        ]));
    }
    fs::write(
        std::env::var("STORAGE_VECTORS").unwrap(),
        serde_json::to_vec_pretty(&vectors).unwrap(),
    )
    .unwrap();
}
