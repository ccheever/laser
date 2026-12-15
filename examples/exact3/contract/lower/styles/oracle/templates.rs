use super::*;
use contract_syntax::TemplatePart::{self, Expr as Interp, Text};

fn part(bytes: &mut Vec<u8>, tag: u8, s: &str) {
    bytes.push(tag);
    bytes.extend((s.len() as u32).to_le_bytes());
    bytes.extend(s.as_bytes());
}

fn check(parts: Vec<TemplatePart>) {
    let mut data = vec![];
    for p in &parts {
        match p {
            Text(s) => part(&mut data, 0, s),
            Interp(Expr::Str(s, _)) => part(&mut data, 1, s),
            Interp(Expr::Number(..)) => part(&mut data, 2, ""),
            Interp(_) => part(&mut data, 3, ""),
        }
    }
    let at = Span::point(81, 23);
    let mut refs = parts
        .iter()
        .filter_map(|p| match p {
            Interp(e) => Some(e),
            _ => None,
        })
        .enumerate();
    let mut bytes = vec![];
    let code = match super::template_words(&parts, at) {
        None => 0,
        Some(words) => {
            let count = words.len();
            for word in words {
                match word {
                    Expr::Str(s, span) => {
                        assert_eq!(span, at);
                        bytes.push(1);
                        part(&mut bytes, 1, &s);
                    }
                    Expr::Template(chunks, span) => {
                        assert_eq!(span, at);
                        bytes.push(3);
                        for p in chunks {
                            match p {
                                Text(s) => part(&mut bytes, 1, &s),
                                Interp(e) => {
                                    let (i, old) = refs.next().unwrap();
                                    assert_eq!(&e, old);
                                    bytes.push(2);
                                    bytes.extend((i as u32).to_le_bytes());
                                }
                            }
                        }
                    }
                    _ => panic!(),
                }
                bytes.push(0);
            }
            assert!(refs.next().is_none());
            (((count + 1) as u64) << 32) | bytes.len() as u64
        }
    };
    emit("template", "", &data, code, &bytes);
}

pub fn run() {
    let at = Span::point(1, 1);
    let dynamic = Interp(Expr::Ident("pad".into(), at));
    let num = Interp(Expr::Number(-0.25, at));
    let literal = |s: &str| Interp(Expr::Str(s.into(), at));
    let text = |s: &str| Text(s.into());
    check(vec![]);
    for s in [
        "",
        " ",
        "1",
        "a",
        "px",
        "x y",
        "(",
        ")",
        "(a b)",
        "a(b c",
        "a(b c) d",
        "a)b",
        "1\t2\u{c}3",
        "4\u{b}5",
        "\u{85}",
        "\u{a0}",
        "\u{e000}",
        "\u{e001}",
        "田/𝜋",
        "\0",
        "a(b(c d)e)f g",
        "a\nb\r c",
        "a  b ",
    ] {
        check(vec![text(s)]);
        check(vec![text("a "), literal(s), text(" x")]);
        check(vec![text(s), dynamic.clone(), text("px 0")]);
        check(vec![text("a"), text(s), text("d"), text("e f")]);
        check(vec![text("0 "), num.clone(), text(s), literal("red")]);
    }
    for left in ["", " ", " 1 ", "a", "calc(", "(a) ", "px ", "0\0"] {
        for right in ["", " ", "px", " 0", ")", " x y", "px 0", "1 2 3 4 5"] {
            for middle in [
                vec![dynamic.clone()],
                vec![num.clone()],
                vec![literal("x")],
                vec![num.clone(), dynamic.clone()],
                vec![literal("1"), num.clone()],
            ] {
                let mut parts = vec![text(left)];
                parts.extend(middle);
                parts.push(text(right));
                check(parts);
            }
        }
    }
}
