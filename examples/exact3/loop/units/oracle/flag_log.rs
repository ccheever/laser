fn lo_flags_log(kind: &str, words: &[&str], seen: &[String], result: &Result<(), String>) {
    use std::io::Write;
    let Some(path) = std::env::var_os("LOOP_FLAG_OBSERVATIONS") else {
        return;
    };
    let mut stream = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .unwrap();
    let (keys, text) = lo_arguments(words);
    let mut visits = Vec::new();
    for s in seen {
        visits.extend_from_slice(&(s.len() as u32).to_le_bytes());
        visits.extend_from_slice(s.as_bytes());
    }
    let error = result.as_ref().err().map_or("", String::as_str).as_bytes();
    writeln!(
        stream,
        "{}\t{keys:?}\t{text:?}\t{visits:?}\t{error:?}",
        lo_kind(kind)
    )
    .unwrap();
}

#[test]
fn lo_flag_cases() {
    for (kind, switches, values) in [
        ("Cargo", CARGO_FLAGS, CARGO_VALUES),
        ("harness", HARNESS_FLAGS, HARNESS_VALUES),
        ("Bun", &[][..], BUN_VALUES),
    ] {
        let run = |words: &[&str]| {
            let _ = flags(words, switches, values, |_| true, kind);
        };
        run(&[]);
        run(&["", "a=x", "🍏", "file.js"]);
        for word in CARGO_FLAGS
            .iter()
            .chain(CARGO_VALUES)
            .chain(HARNESS_FLAGS)
            .chain(HARNESS_VALUES)
            .chain(BUN_VALUES)
            .chain(["-", "--", "--release", "-P", "--test-threads1"].iter())
        {
            run(&[word]);
            run(&["arg", word, "-", "a"]);
            run(&["arg", word, "", "a"]);
            run(&["arg", word, "test", "a", "--other"]);
            run(&["first", word, "dev", "second"]);
            run(&["first", &format!("{word}=dev"), "second"]);
            run(&[&format!("{word}=")]);
            run(&[&format!("{word}=-v")]);
            run(&[&format!("{word}=test")]);
            run(&[&format!("{word}=x=y")]);
        }
        run(&["a", "--profile", "release", "b"]);
        run(&["a", "--profile=release", "b"]);
        run(&[
            "-p",
            "a",
            "--profile",
            "dev",
            "--lib",
            "a",
            "--bin=x",
            "--test",
            "y",
            "b",
        ]);
    }
}
