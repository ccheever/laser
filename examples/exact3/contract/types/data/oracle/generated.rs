use crate::{
    dt::{ask, k},
    static_data::json_cases,
};
pub fn run() {
    let mut seed = 0xa921db33u32;
    let mut random = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize
    };
    let pieces = [
        "",
        "0",
        "1",
        "0.5",
        "true",
        "null",
        "false",
        "-0",
        "00",
        "1E",
        "1e-",
        "1e-650",
        "1e309",
        "-",
        "2.",
        "[]",
        "{}",
        "[",
        "]",
        ":",
        "{",
        "}",
        ",",
        "\"",
        "\\",
        "\t",
        "\r\n",
        "\"a/~\"",
        "\"\\uD800\\uDC01\"",
        "\"\\uD800\"",
        "\"\\u+ABC\"",
        "\"\\uDC00\"",
        "\"\\uXxyz\"",
        "\\u",
        "π",
        "🕊",
        "🪵",
        "\"\\t\\b\\n\"",
        "\"\\\"\"",
    ];
    let path = "assets/語.json";
    let mut count = 0;
    for i in 0..1_000_000u32 {
        let a = pieces[random() % pieces.len()];
        let b = pieces[random() % pieces.len()];
        let ch = char::from(i as u8);
        let text = match i % 16 {
            0 => format!("[{a},{b}]"),
            1 => format!("{{\"{ch}\":{a},\"{ch}\":{b}}}"),
            2 => format!("\"\\u{:04X}\\u{:04X}\"", random() & 65535, random() & 65535),
            3 => format!("\"{ch}{a}{b}\""),
            4 => format!("{{\"a/~\":[{{\"\\u0061\":0,\"a\":{b}}}]}}"),
            5 => format!(
                "-{}.{}e{}",
                random(),
                random(),
                (random() % 712) as i32 - 365
            ),
            6 => format!("{}e+{ch}{a}", random()),
            7 => format!("\"a\\{ch}{a}\""),
            8 => format!("{a}{ch}{b}"),
            9 => format!("{}[{},{}]{}", " \t", a, b, "\r\n"),
            10 => format!("\"\\u{a}{ch}{b}\""),
            11 => format!("{{\"{ch}/~\": [true, {{\"x\":{a}}}], \"{ch}/~\":3}}"),
            12 => format!("{{\"😀\":{{\"🪴\":[{a}]}}}}"),
            13 => format!("{{\"x\":{a},\"y\":{b}}}"),
            14 => format!(
                "\"\\u{:04x}{ch}\\u{:04x}\"",
                0xd800 + random() % 1024,
                random() % 65536
            ),
            _ => {
                let mut v = String::new();
                for _ in 0..random() % 24 {
                    v.push_str(pieces[random() % pieces.len()])
                }
                v
            }
        };
        let mut text = if i % 157 == 0 {
            let n = random() % 68;
            format!("{}{}{}", "[".repeat(n), text, "]".repeat(n))
        } else {
            text
        };
        if i % 65536 == 0 {
            text = format!("\"{}\"", "~".repeat(65536))
        }
        assert_eq!(
            ask(k::ct_data_json, &[], text.as_bytes(), path, "", &[]),
            json_cases::answer(&text, path),
            "seed a921db33 case {i} {text:?}"
        );
        count += 1;
    }
    for tag in 128..=255u8 {
        let raw = [34, tag, 34];
        assert!(std::str::from_utf8(&raw).is_err());
        assert_eq!(ask(k::ct_data_json, &[], &raw, path, "", &[]).0, 0xfffffffe);
    }
    println!("{count}")
}
