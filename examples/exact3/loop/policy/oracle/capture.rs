pub(crate) fn record_policy(data: serde_json::Value) {
    use std::io::Write;
    if let Ok(path) = std::env::var("LO_POLICY_RECORD") {
        let line = format!("{}\t{}\n", std::thread::current().name().unwrap_or("-"), data);
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .unwrap()
            .write_all(line.as_bytes())
            .unwrap();
    }
}

pub(crate) fn check_transition_with_changed(
    before: &str,
    after: &str,
    message: &str,
    inputs: &Inputs,
    changed: &[String],
) -> Result<(), String> {
    let answer = stock_transition(before, after, message, inputs, changed);
    {
        let files: Vec<_> = inputs
            .iter()
            .map(|(name, i)| (name, i.bytes(), i.link.as_ref().map(|x| &x.1)))
            .collect();
        record_policy(serde_json::json!([
            "revision", before, after, message, files, changed, answer
        ]));
    }
    answer
}

pub(crate) fn replay_bounds(file: &str, text: &str) -> Result<[usize; 3], String> {
    let answer = stock_bounds(file, text);
    record_policy(serde_json::json!(["bounds", file, text, answer]));
    answer
}

pub fn transition(before: &str, after: &str) -> Result<(), String> {
    let answer = exact_piece_table::transition(before, after);
    record_policy(serde_json::json!(["public", before, after, answer]));
    answer
}

#[cfg(test)]
#[test]
fn policy_boundaries() {
    let base = "[seconds]\nceiling=9\ngrow=[[-2,'less']]\n[shared_writers]\nceiling=0\n[measured_seconds]\nceiling=8\n";
    for s in [
        base.to_string(),
        base.replace("9", "-1"),
        base.replace("9", "1"),
        base.replace("ceiling=8", ""),
        base.replace("0", "9223372036854775807"),
        base.replace("seconds", "unknown"),
        base.replace("=0", "=0\nceiling=4"),
        base.replace("shared_writers", "other"),
        base.replace("less", " "),
        base.replace("[measured_seconds]", "[other]"),
    ] {
        let _ = replay_bounds(REPLAY, &s);
    }
    let old = "[[piece]]\npath='leaf'\nceiling=9\n";
    for bytes in [
        Ok(vec![255]),
        Err("unavailable".into()),
        Ok(vec![97, 10, 98]),
    ] {
        for target in [None, Some("absent"), Some("other")] {
            let mut item = crate::tree::Input::fixture("leaf/a.rs", bytes.clone());
            item.link = target.map(|p| (p.into(), p.into()));
            let files = [
                ("leaf/a.rs".into(), item),
                (
                    "other".into(),
                    crate::tree::Input::fixture("other", Ok(vec![120])),
                ),
            ]
            .into();
            let _ = check_transition(old, &old.replace("9", "0"), "", &files);
        }
    }
}

#[test]
fn syntax_examples() {
    let date = "[[piece]]\npath='leaf'\nceiling=1\ngrow=[[2,2026-01-02]]";
    let quoted = date.replace("2026-01-02", "'2026-01-02'");
    let _ = transition(date, &quoted);
    let _ = transition(&quoted, date);
    let _ = transition(date, &date.replace("01-02", "01-03"));
    let _ = transition(
        date,
        &date.replace("[2,2026-01-02]", "[2,2026-01-02],[2,'2026-01-02']"),
    );

    for s in [
        "[",
        "01",
        "'unterminated",
        "\"unterminated",
        "falsex",
        "truex",
        "18446744073709551616",
        "0b2",
        "[0b2]",
        "[[1,0b2]]",
        "[1,",
    ] {
        let doc = format!("[[piece]]\npath='leaf'\nceiling={s}");
        let _ = transition("", &doc);
    }
}

// Use the same three Git inputs as union_apple_scalar_edits_duplicate_keys.
// The unmodified case calls the external crate without going through policy.
#[test]
fn apple_union_input() {
    let dir = tempfile::tempdir().unwrap();
    let base = "applier_lines=10\nswift_lines=20\n";
    for (name, n) in [("base", 10), ("left", 12), ("right", 13)] {
        std::fs::write(dir.path().join(name), base.replace("=10", &format!("={n}"))).unwrap();
    }
    let merge = std::process::Command::new("git")
        .current_dir(dir.path())
        .args(["merge-file", "-p", "--union", "left", "base", "right"])
        .output()
        .unwrap();
    assert!(merge.status.success());
    let text = String::from_utf8(merge.stdout)
        .unwrap()
        .trim_end()
        .to_string();
    let err = toml::from_str::<toml::Value>(&text)
        .unwrap_err()
        .to_string();
    record_policy(serde_json::json!(["apple", text, err]));
}

pub fn validate(s: &str) -> Result<(), String> {
    let v = exact_piece_table::validate(s);
    record_policy(serde_json::json!(["validate", s, &v]));
    v
}

pub fn ceilings(s: &str) -> Result<BTreeMap<String, usize>, String> {
    let v = exact_piece_table::ceilings(s);
    record_policy(serde_json::json!(["ceilings", s, &v]));
    v
}
