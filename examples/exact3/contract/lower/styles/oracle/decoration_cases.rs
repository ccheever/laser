use super::*;

fn check(s: &str) {
    let span = Span::point(75, 4);
    let (result, code) = match decoration(s, span) {
        Ok(v) => (v, 0),
        Err(e) => {
            assert_eq!(e.span, span);
            (format!("{}\0{}", e.id, e.message), 1u64 << 32)
        }
    };
    emit("decoration", s, &[], code | result.len() as u64, result.as_bytes());
}

pub fn run() {
    for s in [
        "-exact-system-fill", "-apple-system-not-a-role", "underline -exact-misspelled",
        "", " \t\r\n\x0c", "\u{b}", "\0", "underline-line-through",
        "UNDERLINE-Line-through", "underline solid AUTO currentColor line-through",
        "line-through none underline", "underline\u{a0}line-through", "none()", ") (",
        "solid\tunderline\nline-through", "line-through\x0cunderline", "underline\u{b}none",
        "light-dark(unknown, secondary-label)", "secondary-label(unknown,fill)",
        "secondary-label()", "none foo(fill) secondary-label",
        "foo(\u{2003}secondary-label)", "none AccentColor", "SOLID solid auto auto",
    ] {
        check(s);
    }
    let parts = ["none", "UNDERLINE", "line-through", "solid", "auto", "CurrentColor", "bad"];
    for a in parts {
        check(a);
        for b in parts {
            check(&format!("{a} {b}"));
            for c in parts {
                check(&format!("{a} {b} {c}"));
            }
        }
    }
    for role in exact_kernel_style::COLOR_ROLES {
        let name = role.name;
        check(name);
        check(&format!("solid {}", name.to_ascii_uppercase()));
        check(&format!("light-dark(unknown,{name})"));
        check(&format!("{name}(x)"));
        check(&format!("-exact-{name}"));
    }
}
