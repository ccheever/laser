use crate::{
    captures::*,
    ranges::{CORPORA, Set},
};
use serde_json::json;
fn row(s: &str, browser_value: bool) {
    let result = if browser_value {
        let v = serde_json::from_str(s).unwrap();
        browser::frame(&v).map(|r| vec![r])
    } else {
        parse_frames(7, s.split('\t'))
    };
    let (full, compared, error) = match result {
        Ok(v) => (render_frames(&v), captures::compared(&v), String::new()),
        Err(e) => (String::new(), String::new(), e),
    };
    println!(
        "{}",
        json!(["frame", browser_value, s, full, compared, error])
    );
}
fn main() {
    vectors();
    captures::lc_boundary_rows();
    for s in [
        "",
        " ",
        "tru",
        "fals",
        "nul",
        "{",
        "[1,",
        "[1 1]",
        "[false,]",
        r#"{x}"#,
        r#"{"x" 2}"#,
        r#"{"x":1 1}"#,
        "0 1",
        "1e700",
        "7.",
        "na",
        r#""\q""#,
        r#""\uD800""#,
        r#""\uDC00""#,
        r#""\uXY""#,
        "\"a\n\"",
        "\"a",
    ] {
        let error = serde_json::from_str::<serde_json::Value>(s).unwrap_err();
        println!(
            "{}",
            json!(["reply", s, format!("invalid browser response: {error}")])
        );
    }
    audit_cases();
}

fn audit_cases() {
    // Append to keep the original witness indices stable.
    for s in ["0,0,0,0,0,-2147483648", "0,0,0,0,0,0", "0,0,0,0,0,-1"] {
        row(s, false);
    }
    for value in [
        "hour ",
        "hourx",
        "hours",
        "hou",
        "HOUR",
        "+0",
        "-0",
        "00",
        "1_000",
        "٣",
        "+18446744073709551615",
        "000000000000000000000000000000000001",
        "0x10",
        "\t5",
        "99999999999999999999999",
    ] {
        let v = value.parse::<u64>();
        println!(
            "{}",
            json!(["rotation", value, v.is_ok(), v.unwrap_or_default()])
        );
    }
    for (prefix, count) in [("0,0,0,0,0,0;t=", 1500), ("1,2,3,4,5,6,-1,-2,7,8;c=", 1200)] {
        let input = format!("{prefix}{}", vec!["0,0,1,1"; count].join("/"));
        assert!(parse_frames(7, std::iter::once(input.as_str())).is_ok());
        row(&input, false);
    }
    for idx in 0..10 {
        for value in ["2147483647", "-2147483648"] {
            let mut fields = ["0"; 10];
            fields[idx] = value;
            row(&fields.join(","), false);
        }
    }
    for field in [
        "-0",
        "+0",
        "0000000000000000000001",
        "-0000000002147483648",
        "99999999999",
    ] {
        row(&format!("{field},0,0,0,0,0"), false);
    }
    for tail in [
        ",0,0,0",
        ",0,0,0,0",
        ",0,0,0,0,0",
        ",-1,-2,3,4",
        ";c=0,0,1,1/0,0,1,1;t=",
        ";t=;i=",
        ";i=;t=",
        ";c=0,0,1,1/0,0,1,1;c=",
        ";i=;i=",
        ";;",
        ";t=;",
        ";t",
        ";T=",
        ";té=",
        ";x",
    ] {
        row(&format!("0,0,0,0,0,0{tail}"), false);
    }
    for s in ["--", " -", "-\t", "0,0,-1,0,0,0;x=", "a,0,0,0,0;"] {
        row(s, false);
    }
    for s in [
        "A".repeat(32),
        "0".repeat(33),
        "0".repeat(31),
        "g".repeat(32),
        "é".repeat(16),
        format!("{}\0", "0".repeat(31)),
        String::new(),
    ] {
        println!("{}", json!(["valid", s, is_digest(&s)]));
    }
}
fn vectors() {
    protocol();
    captures::lc_headers();
    println!("{}", json!(["script", include_str!("browser-v2.mjs")]));
    captures::lc_rows();
    for (i, &c) in CORPORA.iter().enumerate() {
        for set in Set::BOTH {
            let path = path(c, set);
            println!(
                "{}",
                json!([
                    "path",
                    i,
                    set as u32,
                    path.strip_prefix(env!("CARGO_MANIFEST_DIR")).unwrap()
                ])
            );
        }
    }
    for value in [
        "",
        "+",
        "0",
        "+42",
        " 7",
        "-1",
        "18446744073709551615",
        "18446744073709551616",
        "hour",
        "Hour",
    ] {
        let v = if value == "hour" {
            Ok(7199u64 / 3600)
        } else {
            value.parse::<u64>()
        };
        println!(
            "{}",
            json!(["rotation", value, v.is_ok(), v.unwrap_or_default()])
        );
    }
    for s in [
        "-",
        "",
        "0,0,0,0,1",
        "0,0,0,0,-1,0",
        "0x0,0,0,0,0",
        "-\t1,2,3,4,5,6\t-",
        "+1,-2,0,4,0,6;-",
        "1,2,3,4,5,6;",
        "0,0,0,0,1,2,3",
        "-2147483648,+2147483647,0,0,1,1",
        "1,2,3,4,5,6,7,8,-1,10",
        "00,-00,0,0,1,2",
        "0,0,0,0,0,0;é=2",
        "0,0,0,0,0,0,1,1,1,1,1,?",
        "0,0,0,0,0,0;t=0,0,0,0/0,0,-1,1",
        "0,0,0,0,0,0;t=0,0,0,0/",
        "0,0,0,0,0,0;i=;t=",
        "0,0,0,0,0,0;i=;c=",
        "0,0,0,0,0,0;c=0,0,1,1",
        "0,0,0,0,0,0;c=1,2,3,4/5,6,7,8;t=",
        "0,0,0,0,0,0;t=;i=",
        "0,0,0,0,0,0;t=;t=",
        "0,0,0,0,0,0;i=;i=",
        "0,0,0,0,0,0;t=1,2,3",
        "0,0,0,0,0,0;t=1,2,3,4,5",
        "2147483648,0,0,0,0,0",
        "-2147483649,0,0,0,0,0",
    ] {
        row(s, false);
    }
    for s in [
        "null",
        "-1",
        "true",
        "{}",
        "[1,2,3,4,5,6]",
        "[1,2,-0,4,5,6]",
        "[1,2,3,4,5,6,7]",
        "[1,2,3,4,5,2147483648]",
        "[1,2,3,4,5,-2147483648]",
        "[[1],2,3,4,5,6]",
        "[[2],1]",
        "[1,2,3,4,5,6.0]",
        r#"{"x":1,"b":0}"#,
        r#"{"\u0066":[1,2,3,4,5,6],"t":[],"i":[[7,8,9,10]],"c":[]}"#,
        r#"{"𝄞":1,"\u0000":2}"#,
        r#"{"f":null,"f":[1,2,3,4,5,6],"p":[3,-4,1,0]}"#,
        r#"{"f":[1,2,3,4,5,6],"p":[0]}"#,
        r#"{"f":[1,2,3,4,5,6],"c":true}"#,
        r#"{"f":[1,2,3,4,5,6],"t":[[1,2,3,4],[]]}"#,
        r#"{"f":[1,2,3,4,5,6],"t":[true]}"#,
    ] {
        row(s, true);
    }
    for (i, &corpus) in CORPORA.iter().enumerate() {
        let [dev, held] = load_both(corpus).unwrap();
        for (seed, v) in dev.iter().take(3) {
            let Expected::Frames(f) = v else {
                unreachable!()
            };
            row(&render_frames(f), false);
            let doc = generate::generate(*seed);
            println!(
                "{}",
                json!(["hex", doc.browser_html(), hex(doc.browser_html())])
            );
        }
        for (seed, v) in held.iter().take(1) {
            let Expected::Digest(d) = v else {
                unreachable!()
            };
            println!("{}", json!(["valid", d, is_digest(d)]));
        }
        for set in Set::BOTH {
            for r in [0, 1, 31, 32, 101] {
                println!(
                    "{}",
                    json!(["sample", i, set as u32, r, sample(corpus, set, r)])
                );
            }
        }
    }
    for s in [
        "",
        "ABCDEF0123456789abcdef0123456789",
        "abcdef0123456789abcdef012345678",
        "ffffffffffffffffffffffffffffffff",
        "fffffffffffffffffffffffffffffffg",
    ] {
        println!("{}", json!(["valid", s, is_digest(s)]));
    }
    for (a, b, c) in [
        ("", "", ""),
        ("first", "middle", "last"),
        ("X\0", "é", "\\\n"),
    ] {
        for host in [false, true] {
            let value = if host {
                format!("{a}\0{b}\0{c}")
            } else {
                format!("{a}\0{c}")
            };
            println!("{}", json!(["digest", a, b, c, host, hex(value)]));
        }
    }
}

fn protocol() {
    for docs in [vec![], vec!["", "x\r\n\t\\\"é"], vec!["a\0b"]] {
        for names in [None, Some(vec![]), Some(vec!["width", "color"])] {
            let value = if let Some(ref n) = names {
                json!({"documents":docs,"names":n})
            } else {
                json!({"documents":docs})
            };
            println!("{}", json!(["request", docs, names, format!("{value}\n")]));
        }
    }
    for s in [
        "[[null]]",
        "[[[1,2,3,4,5,6]]]",
        "[[{\"f\":[1,2,3,4,5,6],\"t\":[]}]]",
        "[[{\"f\":null}]]",
        "[[{\"x\":false}]]",
        "[[1]]",
        "[[]]",
        "[]",
        "false",
        "[true]",
        "[\"test\\nα\"]",
        "[",
        "[]false",
        "[[1,]]",
        "[x]",
        "{1}",
        "[[1e999]]",
    ] {
        let expected = match serde_json::from_str::<serde_json::Value>(s) {
            Err(e) => format!("invalid browser response: {e}"),
            Ok(v) => match v.as_array() {
                None => "browser did not return a document list".into(),
                Some(a) if a.len() != 1 => format!("browser returned {} of 1 documents", a.len()),
                Some(a) => match &a[0] {
                    serde_json::Value::String(d) => {
                        format!("browser gutter observation disagrees with the host input: {d}")
                    }
                    serde_json::Value::Array(b) if b.len() != 1 => {
                        format!("browser returned {} of 1 boxes", b.len())
                    }
                    serde_json::Value::Array(b) => browser::frame(&b[0])
                        .map(|f| render_frames(&vec![f]))
                        .unwrap_or_else(|e| e),
                    _ => "browser did not return a box list".into(),
                },
            },
        };
        println!("{}", json!(["reply", s, expected]));
    }
    for s in [
        "", "a", "a/b.abc", ".foo", "a.α", "a.b.c", "x/", "/file", "x/.file",
    ] {
        println!(
            "{}",
            json!(["temp", s, std::path::Path::new(s).with_extension("tmp-321")])
        );
    }
}
