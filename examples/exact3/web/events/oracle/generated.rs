// A fresh process for each bypass fault. The production archive remains unchanged.
mod k {
    include!("guarded.rs");
}
include!("original.rs");

fn main() {
    let mut state = 0x243f_6a88_85a3_08d3u64;
    let mut rand = |n: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state as usize % n
    };
    let spans = [
        "",
        "x",
        "aa",
        "\n",
        "\r\n",
        "☃",
        "😀",
        "a",
        "/*enter*/",
        "/",
        ":",
        "ö",
        "<-->",
        "\u{2028}\u{2029}",
        "\\",
        "\"",
        "\u{0}",
    ];
    let escapes = [
        r"\n",
        r"\r",
        r"\t",
        r"\b",
        r"\f",
        r"\/",
        r#"\""#,
        r"\u0061",
        r"\ud800",
        r"\udfff",
        r"\ud83d\ude00",
        r"\u0000",
        r"\u",
        "\\",
        "[]",
        "{}",
    ];
    let mut dst = [0u8; 8192];
    let rounds = 1_000_000;
    for i in 0..rounds {
        let hook = spans[rand(spans.len())];
        let replacement = spans[rand(spans.len())];
        let mut text = String::new();
        for _ in 0..rand(12) {
            text.push_str(spans[rand(spans.len())]);
        }
        if i % 3 != 0 {
            text.push_str(hook);
        }
        if i % 3 == 1 {
            text.insert_str(0, hook);
        }
        if i % 16384 == 0 {
            text.push_str(&"x".repeat(1024));
        }
        let expected = replace_once(&text, hook, replacement).ok();
        let n = k::web_events_replace(
            text.as_bytes(),
            hook.as_bytes(),
            replacement.as_bytes(),
            &mut dst,
        )
        .unwrap();
        assert_eq!(
            n,
            expected.as_ref().map_or(-4, |s| s.len() as i64),
            "replace {i} {text:?} {hook:?}"
        );
        if let Some(s) = expected {
            assert_eq!(
                &dst[..n as usize],
                s.as_bytes(),
                "replace {i} {text:?} {hook:?}"
            );
        }
        let mut json = if i % 4 == 0 {
            serde_json::to_vec(&text).unwrap()
        } else {
            let mut arg = b" \r\n\t\"".to_vec();
            for _ in 0..rand(8) {
                arg.extend_from_slice(escapes[rand(escapes.len())].as_bytes());
            }
            if i % 5 == 0 {
                arg.push((i / 5) as u8);
            }
            if i % 6 != 0 {
                arg.extend_from_slice(b"\"\n");
            }
            arg
        };
        if i % 23 == 0 {
            json.extend_from_slice(b"[]");
        }
        let expected = serde_json::from_slice::<String>(&json).ok();
        let n = k::web_commands_target(&json, &mut dst).unwrap();
        assert_eq!(
            n,
            expected.as_ref().map_or(-2, |s| s.len() as i64),
            "target {i} {json:?}"
        );
        if let Some(s) = expected {
            assert_eq!(&dst[..n as usize], s.as_bytes(), "target {i} {json:?}");
        }
        let a = format!("/{}/{}/{}", hook, replacement, text);
        let b = match i % 4 {
            0 => a.clone(),
            1 => format!("/{hook}/{replacement}/"),
            2 => format!("/{hook}/:{text}"),
            _ => format!("/{replacement}/{text}"),
        };
        let n = k::web_commands_path(a.as_bytes(), b.as_bytes()).unwrap();
        let shared = a
            .split('/')
            .skip(1)
            .take_while(|s| !s.is_empty() && !s.starts_with(':'))
            .zip(b.split('/').skip(1))
            .take_while(|(l, r)| l == r)
            .map(|(s, _)| s.len() + 1)
            .sum::<usize>();
        assert_eq!(n, shared as i64, "path {i} {a:?} {b:?}");
        let id = format!(
            "{text}{}",
            char::from_u32(i as u32 % 0x110000).unwrap_or('\u{301}')
        );
        let n = k::web_focus_error(b"focus", id.as_bytes(), &mut dst).unwrap();
        let error=format!("browser Command focus target {id:?} is ambiguous; use an id unique to the mount or call focus from its keyed row");
        assert_eq!(
            &dst[..n as usize],
            error.as_bytes(),
            "focus diagnostic {i} {id:?}"
        );
        let quoted = serde_json::to_string(&text)
            .unwrap()
            .replace('<', "\\u003c")
            .replace("-->", "--\\u003e")
            .replace('\u{2028}', "\\u2028")
            .replace('\u{2029}', "\\u2029");
        let n = k::web_focus_row(1, 1, 1, 1, text.as_bytes(), &mut dst).unwrap();
        let row = format!(",focus:[{quoted},k]");
        assert_eq!(&dst[..n as usize], row.as_bytes(), "focus {i} {text:?}");
    }
    println!("{rounds}");
}
