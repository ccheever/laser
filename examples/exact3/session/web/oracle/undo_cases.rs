fn inverses(web: &mut Web, app: &Path) {
    use exact_session_host::SourceSplice;
    use sha2::{Digest, Sha256};
    let sha = |s: &str| format!("{:x}", Sha256::digest(s.as_bytes()));
    for (before, was, written, p, bad) in [
        ("abc", "a", "A", 0, false),
        ("abc", "c", "", 2, false),
        ("abc", "", "d", 3, false),
        ("abc", "x", "", 0, false),
        ("abc", "c", "", 3, false),
        ("abc", "", "", 4, false),
        ("éê", "é", "è", 0, false),
        ("éê", "", "x", 1, false),
        ("a", "a", "b", 0, true),
        ("", "", "", 0, false),
    ] {
        let mut result = before.to_string();
        if before.get(p..p + was.len()) == Some(was) {
            result.replace_range(p..p + was.len(), written);
        }
        let digest = if bad { sha("unrelated") } else { sha(&result) };
        let splice = SourceSplice {
            file: "app.contract".into(),
            start: p,
            was: was.into(),
            written: written.into(),
            after_sha256: digest.clone(),
        };
        println!(
            "{}",
            json!([
                "splice",
                before,
                was,
                written,
                p,
                digest,
                splice.apply(before)
            ])
        );
    }
    let token = Record::SetToken {
        name: "note.ink".into(),
        value: "#B91C1C".into(),
        range: None,
    };
    let style = Record::SetStyle {
        test_id: "edit".into(),
        property: "opacity".into(),
        value: "0.7".to_owned().into(),
    };
    for (file, record) in [
        ("elsewhere", &style),
        ("app.contract", &style),
        ("elsewhere", &token),
        ("app.forma", &token),
    ] {
        let bad = SourceSplice {
            file: file.into(),
            start: 0,
            was: "x".into(),
            written: "z".into(),
            after_sha256: sha("z"),
        };
        let answer = web.send_inverse(record.clone(), &bad);
        assert!(answer.result.is_err());
        println!("{}", json!(["refused", file, record, answer]));
    }
    let before = std::fs::read_to_string(app.join("app.contract")).unwrap();
    let malformed=SourceSplice {
        file:"app.contract".into(),start:0,was:before.clone(),written:"}".into(),after_sha256:sha("}"),
    };
    assert_eq!(malformed.apply(&before).unwrap(),"}");
    let refused=web.send_inverse(style.clone(),&malformed);
    assert!(refused.result.is_err());
    println!("{}",json!(["invalid_plan",malformed.written,refused]));
    let after = before.replace("opacity=1", "opacity=0.7");
    let splice = SourceSplice {
        file: "app.contract".into(),
        start: before.find("opacity=1").unwrap() + 8,
        was: "1".into(),
        written: "0.7".into(),
        after_sha256: sha(&after),
    };
    let answer = web.send_inverse(style, &splice);
    assert!(answer.result.is_ok(), "{answer:?}");
    let decision = web.decide_edit(true);
    println!("{}", json!(["inverse", answer, decision, web.build]));
}
