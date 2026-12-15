use super::*;

fn check(text: &str) {
    let at = Span::point(801, 31);
    let mut dst = Vec::new();
    let kind = match vertical_align(text, at) {
        Ok([Expr::Str(name, a), shift]) => {
            assert_eq!(a, at);
            dst.extend(name.as_bytes());
            dst.push(0);
            match shift {
                Expr::Number(v, b) => {
                    assert_eq!(b, at);
                    dst.extend(v.to_le_bytes());
                    0
                }
                Expr::Str(v, b) => {
                    assert_eq!(b, at);
                    dst.extend(v.as_bytes());
                    2
                }
                _ => panic!("shift"),
            }
        }
        Err(e) => {
            assert_eq!(e.span, at);
            dst.extend(format!("{}\0{}", e.id, e.message).as_bytes());
            1
        }
        _ => panic!("alignment"),
    };
    let word = text.trim().to_ascii_lowercase();
    let mut probe = exact_kernel_style::StyleProps::default();
    let response = probe.set_dynamic(
        StyleId::BaselineShift,
        &exact_kernel_style::StyleValue::Text(word.as_str().into()),
    );
    let mut completion = vec![if response.is_ok() { 1 } else { 2 }];
    completion.extend(word.as_bytes());
    emit(
        "vertical",
        text,
        &completion,
        (kind << 32) | dst.len() as u64,
        &dst,
    );
}

pub fn run() {
    for s in [
        "baseline",
        "middle",
        "text-top",
        "text-bottom",
        "sub",
        "super",
        "top",
        "bottom",
        "center",
        "auto",
        "inherit",
        "unset",
        "calc(2px + 1em)",
        "min(1px,50%)",
        "ß",
        "\0",
        "baseline\0",
        "base line",
        "\u{200b}",
        "",
        "calc(-1px)",
        "var(--amount)",
    ] {
        check(s);
        check(&format!("\u{a0}{}\u{2003}", s.to_ascii_uppercase()));
        check(&format!("\t{s}%\n"));
    }
    for value in [
        "", "-", "+1", "-.2", "-0", "0", "0.0", "1", "1e-2", "1.2.3", "-3", "1e80", "NaN", "inf",
        "0x20",
    ] {
        for unit in [
            "", "px", "EM", "%", "rem", "vw", "vH", "fr", "PT", "ch", "cm", "ex", "deg", " px",
            "\0",
        ] {
            check(&format!(" {value}{unit}\n"));
        }
    }
}
