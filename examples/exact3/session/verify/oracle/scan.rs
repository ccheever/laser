use exact_session_verify::canonical::scan_rust_statics_in_source as scan;

fn compare(bytes: &[u8], record: bool) {
    let mut rows = [0u32; 192];
    let n = vfy::vfy_scan(bytes, &mut rows).unwrap();
    let paged = super::inventory::scan_windows(bytes, 7);
    let Ok(text) = std::str::from_utf8(bytes) else {
        assert!(paged.is_none());
        assert_eq!(n, -1, "{bytes:?}");
        return;
    };
    let expected = scan("test.rs", text);
    assert_eq!(expected.len() as i64, n, "{text:?}");
    let flat: Vec<_> = rows[..expected.len() * 3]
        .iter()
        .map(|&n| u64::from(n))
        .collect();
    assert_eq!(paged.as_deref(), Some(flat.as_slice()), "paged {text:?}");
    let mut offsets = vec![];
    for (row, (_, line, name)) in rows.chunks_exact(3).zip(&expected) {
        let lo = row[1] as usize;
        let hi = row[2] as usize;
        assert_eq!(
            (row[0] as usize, &text[lo..hi]),
            (*line, name.as_str()),
            "{text:?}"
        );
        if record {
            let start = text
                .split_inclusive('\n')
                .take(line - 1)
                .map(str::len)
                .sum::<usize>();
            let first = &text[start..].split(':').next().unwrap();
            let offset = start + first.rfind(name).unwrap();
            offsets.extend([*line, offset, offset + name.len()]);
        }
    }
    if record {
        println!("{}", serde_json::json!([text, offsets]));
    }
}

pub fn run() {
    for input in [
        "#[cfg(test)]\nmod test { \"x}\"\nstatic LEAK:\n}\nstatic KEEP:\n",
        "static UNLISTED_MUTABLE_CACHE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);\n",
        "", "static A:", "static Z9_: u8;", "static 0:\nstatic _Q:\nstatic @:\nstatic [:\nstatic A@:\nstatic A[:\nstatic A/:\nstatic A::",
        "pub static X :\r\npub(crate) static mut Y:\npub(self) static A0:\npub(super) static B_:",
        "static\tA:\nstatic A   x:\nstatic A \nstatic \nstatic mut \nstatic Aa:\nstatic :\nstatic A",
        " // static A:\n static B://{\nstatic C//:\nstatic D:\nstatic E:\n",
        "\u{2009}static \u{85}mut \u{a0}A\u{3000}:\u{3000}\n",
        "#[cfg(test)]\n#x\n //x\nmod t {\nstatic T:\n{\n}\n}\nstatic X:",
        "#[cfg(test)]\nstatic A: u8;\nstatic B:\n#[cfg(test)]\nstatic C:",
        "#[cfg(test)]\nmod t { \"}\"\nstatic Q:\n}\nstatic R:\n",
        "#[cfg(test)]\nmod t { \"\\\"}\"\nstatic Q:\n}\nstatic R:\n",
        "#[cfg(test)]\nmod t { \"\\\\\" }\nstatic Q:\n",
        "{\n#[cfg(test)]\n{\n}}\nstatic X:\n",
        "static A: /\nstatic A: //\nstatic Z:\nstatic _:\nstatic _9:",
        "#[cfg(test)]\n#[cfg(test)]\n#\n\nstatic A: u8; \nstatic B: u8;",
        "static A0:\nstatic A9:\nstatic A_:\nstatic A10:\nstatic A;:\nstatic AZ:\nstatic AA:",
        "#[cfg(test)]\nmod t {\nfirst\nstatic HIDDEN:\n}\nstatic SHOW:\n",
    ] { compare(input.as_bytes(),true); }
    let mut seed = 0x45b76ee81u64;
    let mut pick = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as usize % n
    };
    let tokens = [
        "",
        " ",
        "\n",
        "\r\n",
        "\r",
        "\x00",
        "\t",
        "\u{2006}",
        "\u{feff}",
        "#[cfg(test)]",
        "{",
        "}",
        "}}",
        "mod t {\n",
        "static ",
        "mut ",
        "pub ",
        "pub(self) ",
        "pub(super) ",
        "pub(crate) ",
        "#[]",
        "static X:",
        "static X: u32;\n",
        "static Z1_:\n",
        "\nstatic Q:\n",
        "pub static mut A: u8;\n",
        ":",
        ";",
        "//",
        "\\",
        "\"",
        "A",
        "_",
        "0",
        "a",
        "\u{1f30d}",
    ];
    let mut buffer = Vec::new();
    for i in 0..1_000_000 {
        buffer.clear();
        for _ in 0..pick(25) {
            buffer.extend_from_slice(tokens[pick(tokens.len())].as_bytes());
        }
        if i % 8 == 0 {
            buffer.insert(pick(buffer.len() + 1), (i / 8) as u8);
        }
        compare(&buffer, false);
    }
    eprintln!("scan 1000000");
}
