// Independent IEEE bits for both CSS parameters, including all classes.
// This tests service requests and completions. Full generated documents
// also run through the shipping parser and URL service in the Rust suite.
fn piece(record: bool, i: usize) {
    let cases = [
        0u32, 0x80000000, 1, 0x80000001, 0x7f800000, 0xff800000, 0x7fc00001, 0x7f800001,
        0x3f800000, 0x3f800001, 0x7f7fffff, 0xbf800000,
    ];
    let seed = (i as u32).wrapping_mul(0x137b41f1).wrapping_add(0x15fb67);
    let scale = f32::from_bits(if i < 24 { cases[i % 12] } else { seed });
    let indent = f32::from_bits(if i < 24 {
        cases[11 - i % 12]
    } else {
        seed.rotate_left(13) ^ 0xb564870f
    });
    let refs = [
        ("", ""),
        ("  \u{3000} ", ""),
        ("  /a\u{2003}", "https"),
        ("x", "https"),
        ("mailto:hé@example.com", "mailto"),
        ("tel:7", "tel"),
        ("mailto://user@test", "mailto"),
        ("tel://[::g]", ""),
        ("https://[::1]/", "https"),
        ("http://a", "http"),
        ("javascript:x", ""),
        ("https://[::g]/", ""),
        ("a b", "https"),
        ("a\\b", "https"),
        ("#foo", "https"),
        ("x;y", "https"),
        ("mailto:", "mailto"),
        ("tel:", "tel"),
        ("mailto:/a", "mailto"),
        ("tel:/", "tel"),
        ("MAILTO:a", "mailto"),
        ("httpz:x", "httpz"),
        ("tel://user@test", "tel"),
        ("ftp://a/", "ftp"),
    ];
    let (raw, scheme) = refs[i % refs.len()];
    let href = raw.trim();
    let atom = i % 41 == 0;
    let role = if i < 24 { 1 } else { seed % 4 };
    let italic = seed & 16 != 0;
    let mono = seed & 32 != 0;
    let strike = seed & 64 != 0;
    let hang = seed & 128 != 0;
    let mut a = [
        atom as u32,
        role,
        italic as u32,
        mono as u32,
        strike as u32,
        hang as u32,
        scale.to_bits(),
        indent.to_bits(),
        0,
    ];
    let query = |words: &[u32], resolved: &str, want: &str| {
        if record {
            let hex = |s: &str| s.bytes().map(|v| format!("{v:02x}")).collect::<String>();
            println!(
                "75\t{}\t0,{},{}\t{}{}\t{}",
                words
                    .iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join(","),
                raw.len(),
                raw.len() + resolved.len(),
                hex(raw),
                hex(resolved),
                hex(want)
            );
        } else {
            assert_eq!(
                bridge::emit(75, words, &[raw, resolved]),
                want,
                "piece {i} {words:?}"
            );
        }
    };
    if atom {
        query(&a, "", "Emarkup atoms need their own reader activation");
        return;
    }
    let mut resolved = "";
    let mut link = false;
    if role == 1 && !href.is_empty() {
        query(&a, "", "P");
        if href == "javascript:x" {
            a[8] = 2;
        } else {
            a[8] = 1;
            // The fast classes have a known scheme at this fixed base.
            if !matches!(
                href,
                "/a" | "x"
                    | "#foo"
                    | "x;y"
                    | "mailto:hé@example.com"
                    | "tel:7"
                    | "mailto:"
                    | "tel:"
                    | "mailto:/a"
                    | "tel:/"
            ) {
                query(&a, "", &format!("Q{href}"));
                a[8] = 3;
                resolved = scheme;
            }
            link = matches!(scheme, "http" | "https" | "mailto" | "tel");
        }
    }
    let flags = italic as u32
        | (mono as u32) << 1
        | (strike as u32) << 2
        | (link as u32) << 3
        | ((role == 2 || role == 3) as u32) << 4
        | (hang as u32) << 5;
    let css = if scale != 1.0 {
        scale.to_string()
    } else {
        String::new()
    };
    let px = if indent > 0.0 {
        indent.to_string()
    } else {
        String::new()
    };
    query(&a, resolved, &format!("R{flags};{css},{px};{href}"));
}
