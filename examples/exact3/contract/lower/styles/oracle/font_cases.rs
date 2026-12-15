use super::*;

fn check(s: &str) {
    let span = Span::point(75, 12);
    let mut bytes = vec![];
    let status = match font(s, span) {
        Ok([Expr::Str(style, a), Expr::Str(size, b)]) => {
            assert_eq!(a, span);
            assert_eq!(b, span);
            bytes.extend(style.as_bytes());
            bytes.push(0);
            bytes.extend(size.as_bytes());
            0
        }
        Ok(_) => unreachable!(),
        Err(e) => {
            assert_eq!(e.span, span);
            bytes = format!("{}\0{}", e.id, e.message).into_bytes();
            1u64 << 32
        }
    };
    emit("font", s, &[], status | bytes.len() as u64, &bytes);
    emit(
        "font_clear",
        s,
        &[],
        match font_clear(s) {
            Some("inherit") => 1,
            Some("unset") => 2,
            None => 0,
            _ => unreachable!(),
        },
        &[],
    );
}

pub fn run() {
    for s in [
        "",
        "\u{2003}INHERIT\t",
        "unset",
        "\u{b}Unset\u{c}",
        "-exact-",
        "  normal",
        "inherit !important",
        "-exact-Title-1",
        "\t-exact-title-1\r",
        "-exact-headlin-e",
        "-exact-titlE1",
        "-exact-title--2",
        "-apple-system-title-1",
        "-exact-bod-y",
        "-exact-largeTitle",
        "-exact-Body ",
        "\u{2003}-exact-body",
        "-apple-system-callout",
        "-exact-title3\0",
        "-éxact-body",
        "inherit",
        "UnSet",
    ] {
        check(s);
    }
    for style in exact_kernel_style::TEXT_STYLES {
        for name in [format!("-exact-{}", style.name), style.alias.into()] {
            check(&name);
            check(&name.to_ascii_uppercase());
            check(&format!("\x0c{name}\r\t"));
            check(&format!("\u{a0}{name}"));
            check(&format!("{name}-"));
            if let Some((i, _)) = name.char_indices().last() {
                check(&format!("{}-{}", &name[..i], &name[i..]));
            }
        }
    }
}
