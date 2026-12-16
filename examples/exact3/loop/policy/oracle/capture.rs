fn record_policy(data: serde_json::Value) {
    use std::io::Write;
    if let Ok(path) = std::env::var("LO_POLICY_RECORD") {
        let line = format!("{}\n", data);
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
    if std::thread::current()
        .name()
        .unwrap_or("")
        .starts_with("pieces::")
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
