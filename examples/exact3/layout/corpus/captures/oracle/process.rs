fn traces() -> usize {
    use std::{fs, path::PathBuf};
    let root = PathBuf::from(std::env::var("LC_CHILD").unwrap());
    let mut count = 0;
    for (i, mode) in [
        "eof",
        "startup",
        "close",
        "[",
        "[]",
        "[null]",
        "[[null]]",
        "[[{\"f\":[1,2,3,4,5,6],\"p\":[0,0,9,8],\"i\":[]}]]",
        "[[1,2]]",
        "[[{}]]",
        "[\"α\\n\"]",
        "[[1]]",
        "[true]",
        "[[[\"hello\",null,\"\\u00e6\"]]]",
    ]
    .iter()
    .enumerate()
    {
        fs::write(root.join("mode"), mode).unwrap();
        let corpus = CORPORA[[0, 1, 9][i % 3]];
        let doc = document::Node::default();
        macro_rules! drive {
            ($browser:ty) => {{
                fs::write(root.join("trace"), b"").unwrap();
                let result = match <$browser>::start_for(corpus) {
                    Err(e) => Err(e),
                    Ok(mut b) => {
                        if i == 13 {
                            b.computed(&[&doc], &["width", "height"])
                                .map(|v| format!("{v:?}"))
                        } else {
                            b.capture_candidates(&[&doc]).map(|v| format!("{v:?}"))
                        }
                    }
                };
                (result, fs::read(root.join("trace")).unwrap())
            }};
        }
        let stock = drive!(browser::Browser);
        let port = drive!(port_browser::Browser);
        assert_eq!(port, stock, "mode {mode}");
        count += 1;
    }
    let file = root.join("sample.data");
    adapter::atomic_write(&file, "first").unwrap();
    adapter::atomic_write(&file, "second").unwrap();
    assert_eq!(fs::read(&file).unwrap(), b"second");
    fs::remove_file(&file).unwrap();
    fs::create_dir(&file).unwrap();
    let error = reference::atomic_write(&file, "fail");
    assert!(error.is_err());
    assert_eq!(error, adapter::atomic_write(&file, "fail"));
    assert!(
        !file
            .with_extension(format!("tmp-{}", std::process::id()))
            .exists()
    );
    fs::remove_dir(&file).unwrap();
    count
}

// Compare the original capture_html suffix on the same JSON, including
// the precedence of fatal errors over earlier per-document diagnostics.
fn messages() -> [usize; 6] {
    let mut totals = [0; 6];
    let mut state = 0x9bf3247508a3cc1eu64;
    let mut draw = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state as usize
    };
    let node = document::Node::default();
    let docs = [&node, &node];
    let counts = [1, 1];
    let boxes = [
        "[null]",
        "[]",
        "false",
        "null",
        r#""gutter\nα""#,
        "[[1,2,3,4,5,6]]",
        r#"[{"f":[0,1,2,3,4,5],"p":[6,7,8,9],"t":[]}]"#,
        r#"[{"f":null,"f":[1,2,3,4,5,6],"i":[[1,2,3,4]]}]"#,
        "[[1e2,2,3,4,5,6]]",
        "[[0,0,0,0,0,0],null]",
        r#"[{"\u0066":true}]"#,
        r#"[{"x":0,"a":1}]"#,
        "{}",
        r#""\ud834\udd1e""#,
        "[1]",
        "[{}]",
    ];
    let parts = [
        "null",
        "[]",
        "[1]",
        "true",
        r#""\u0000""#,
        r#""x""#,
        r#""é""#,
        r#""\u0061\u0062""#,
    ];
    for i in 0..1_000_000 {
        let n = draw() % 3;
        let width = if i % 8 == 0 { draw() % 3 } else { n };
        let mut s = String::from("[");
        for j in 0..width {
            if j > 0 {
                s.push(',')
            }
            s.push_str(boxes[draw() % boxes.len()]);
        }
        s.push(']');
        if i % 7 == 0 {
            s.pop();
        }
        if i % 307 == 0 {
            s = format!("{}0{}", "[".repeat(i % 131), "]".repeat(i % 131));
        }
        let want = browser::lc_response(&s, &docs[..n]);
        let got = adapter::candidates(&s, &counts[..n], false);
        assert_eq!(got, want, "message {i} {s}");
        let strict = want.and_then(|rows| rows.into_iter().collect::<Result<Vec<_>, _>>());
        let port = adapter::candidates(&s, &counts[..n], true)
            .map(|rows| rows.into_iter().map(Result::unwrap).collect::<Vec<_>>());
        assert_eq!(strict, port, "strict {i} {s}");
        totals[got.is_ok() as usize] += 1;
        let value = format!("[[[{},{}],[]],[]]", parts[draw() % 8], parts[draw() % 8]);
        let expected =
            serde_json::from_value::<adapter::Styles>(serde_json::from_str(&value).unwrap());
        let actual = adapter::computed(&value);
        assert_eq!(
            expected.map_err(|e| format!("invalid computed style: {e}")),
            actual,
            "styles {i} {value}"
        );
        totals[2 + actual.is_ok() as usize] += 1;
        let number = draw() as u64;
        let value = match i % 5 {
            0 => format!("+{number}"),
            1 => format!("{number}0"),
            2 => format!("-{number}"),
            3 => format!("{number} "),
            _ => number.to_string(),
        };
        let mut dst = [0];
        let ok = lc::lc_captures_rotation(value.as_bytes(), 0, &mut dst).unwrap();
        assert_eq!(
            ok.then_some(dst[0]),
            value.parse().ok(),
            "rotation {i} {value}"
        );
        totals[4 + ok as usize] += 1;
    }
    assert!(totals.iter().all(|n| *n != 0));
    totals
}
