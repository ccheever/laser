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
        let value = match i % 8 {
            0 => format!("+{number}"),
            1 => format!("{number}0"),
            2 => format!("-{number}"),
            3 => format!("{number} "),
            4 => format!("hour{number}"),
            5 => "hour ".into(),
            6 => "hourx".into(),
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

// Exercise the private control protocol separately from frame parsing.
fn controls() -> [usize; 3] {
    use serde_json::{Value, json};
    let mut totals = [0; 3];
    let mut seed = 0x4072cf82412303cbu64;
    let mut draw = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as usize
    };
    let css = [
        "",
        ":",
        "a:b",
        "b:c",
        "a",
        "c",
        "calc(1px + 30%)",
        "\"\\\r\n",
        "α\0",
        "max-content",
    ];
    let tokens = [
        "false",
        "true",
        "null",
        "1.5",
        "-0",
        "-4",
        "18446744073709551615",
        "1e999",
        r#""\ud800""#,
        r#""\ud834\udd1e""#,
        "[]",
        r#"{"a":1,"\u0061":null}"#,
        "[",
        r#""ä""#,
    ];
    for i in 0..1_000_000 {
        let mut rows = Vec::new();
        for _ in 0..draw() % 5 {
            rows.push([css[draw() % css.len()], css[draw() % css.len()]]);
        }
        let v = json!({"properties":rows});
        assert_eq!(
            adapter::control(&v).unwrap(),
            format!("{v}\n").as_bytes(),
            "{i} {v}"
        );
        totals[0] += 1;
        let mut s = format!(
            "[{},\n{}]",
            tokens[draw() % tokens.len()],
            tokens[draw() % tokens.len()]
        );
        if i % 31 == 0 {
            s = format!("\"{}\"", char::from((i % 256) as u8))
        }
        if i % 307 == 0 {
            s = format!("{}0{}", "[".repeat(i % 131), "]".repeat(i % 131))
        }
        if i % 11 == 0 {
            s.pop();
        }
        let stock =
            serde_json::from_str::<Value>(&s).map_err(|e| format!("invalid browser response: {e}"));
        assert_eq!(stock, adapter::control_value(&s), "{i} {s:?}");
        totals[1 + stock.is_ok() as usize] += 1;
    }
    totals
}

// Compare just the bytes delivered by read_until, including malformed
// UTF-8. Bytes after the first LF belong to the next call.
fn lines() -> [usize; 3] {
    use std::io::BufRead;
    let mut counts = [0; 3];
    let mut seed = 0xd6e8feb86659fd93u64;
    let parts: &[&[u8]] = &[
        b"",
        b"\r\n",
        b" ",
        b"\t",
        "α".as_bytes(),
        "\u{3000}".as_bytes(),
        "\u{0085}".as_bytes(),
        b"\xef\xbb\xbf",
        b"\xed\xa0\x80",
        b"\xf0\x80\x80\x80",
        b"\0",
        b"ready",
    ];
    for i in 0..1_000_000 {
        let mut bytes = Vec::new();
        for _ in 0..i % 8 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            bytes.extend_from_slice(parts[seed as usize % parts.len()]);
        }
        if i % 3 == 0 {
            bytes.push(i as u8)
        }
        let mut original = String::new();
        let mut input = Vec::new();
        bytes.as_slice().read_until(b'\n', &mut input).unwrap();
        let expected = match bytes.as_slice().read_line(&mut original) {
            Err(_) => {
                counts[0] += 1;
                -2
            }
            Ok(0) => {
                counts[1] += 1;
                -3
            }
            Ok(_) => {
                counts[2] += 1;
                original.trim_end().len() as i64
            }
        };
        assert_eq!(
            expected,
            lc::lc_browser_line(&input).unwrap(),
            "{i} {bytes:?}"
        );
    }
    counts
}
