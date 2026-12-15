fn lo_time_log(u: &Unit, answer: &Result<(), String>) {
    use std::io::Write;
    let Some(path) = std::env::var_os("LOOP_TIMING_OBSERVATIONS") else {
        return;
    };
    let (paths, commands, text, n) = lo_time_data(u);
    let line =
        serde_json::to_string(&(&u.id, paths, commands, text, n, answer.as_ref().err())).unwrap();
    let mut out = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .unwrap();
    writeln!(out, "{line}").unwrap();
}

#[test]
fn lo_time_cases() {
    let mut seed = 0x72315010;
    for i in 0..512 {
        let unit = lo_time_sample(&mut seed, i);
        let _ = check_timing_inputs(&unit);
    }
    let path = "loop/tables/recorded.jsonl";
    for c in "09AZaz[@{/:.".chars() {
        for check in [format!("{c}{path}"), format!("{path}{c}")] {
            let _ = check_timing_inputs(&Unit {
                check,
                ..Default::default()
            });
        }
    }
    for value in [
        "./",
        "././.",
        "./abc",
        "l/o",
        "l/",
        "lo/op/tables/recorded.jsonl",
        "loop/tables/r",
        "loop/src/x/recorded.jsonl",
        "loop/tables/recorded.jsonl/x/",
        "loop/tables/recorded.jsonl/a/b/c",
        "loop/tables/recorded.jsonl/a",
        "loop/tables/recorded.jsonl/(x)",
        "loop/tables/recorded.jsonl/a/",
        "loop/tables/recorded.jsonlX/",
        "loop/tables/recorded.jsnnl",
        "loop/tables/replayed.jsonl",
        "loop/tables/recorded.jsonl/.a",
        "loop/src/hourly/recorded.jsonl/",
        "loop/tables/recorded.jsonl/.",
        "loop/tables/recorded.jsonl/é",
        "loop/tab/es/recorded.jsonl",
        "loop/tables/recor/ded.jsonl/",
        "loop/tables/recorded.jsonlA",
        "loop/tables/recorded.jsonl/..",
        "loop/tables/recorded.jsonl//a/",
    ] {
        let _ = check_timing_inputs(&Unit {
            paths: vec![value.into()],
            ..Default::default()
        });
    }
    for check in [
        r#""loop/t\ables/recorded.jsonl""#.to_string(),
        r#""loop/tables/\recorded.jsonl" loop/table/recorded.jsonl"#.to_string(),
        r#""z\_loop/tables/recorded.jsonl""#.to_string(),
        r#""loop\//tables/recorded.jsonl""#.to_string(),
        format!("\\\n#{path}"),
        format!("''#{path}"),
        format!("\\x#{path}"),
    ] {
        let _ = check_timing_inputs(&Unit {
            check,
            ..Default::default()
        });
    }
    for path in ["loop/tAbles/recorded.jsonl", "lOop/tables/recorded.jsonl"] {
        let _ = check_timing_inputs(&Unit {
            id: "typo".into(),
            paths: vec![path.into()],
            ..Default::default()
        });
    }
    let _ = check_timing_inputs(&Unit {
        id: "escape".into(),
        check: r#""loop/tables/recorded.jsonl\_""#.into(),
        ..Default::default()
    });
    let long = "./".repeat(48);
    for value in [format!("{long}{path}"), format!("{long}/{path}")] {
        let _ = check_timing_inputs(&Unit {
            paths: vec![value],
            ..Default::default()
        });
    }
    let check = crate::hourly::timings::DATA.join(" ");
    let _ = check_timing_inputs(&Unit {
        id: "all".into(),
        check,
        ..Default::default()
    });
}
