use super::*;

fn value(word: &str, span: Span) -> Expr {
    match word {
        "?" => Expr::Ident("v".into(), span),
        "-" => Expr::None(span),
        "let" => Expr::Let {
            name: "x".into(),
            value: Box::new(value("?", span)),
            body: Box::new(value("none", span)),
            span,
        },
        _ => match word.split_once('|') {
            Some((a, b)) => Expr::Ternary(
                Box::new(value("?", span)),
                Box::new(value(a, span)),
                Box::new(value(b, span)),
                span,
            ),
            None => Expr::Str(word.into(), span),
        },
    }
}

fn check(tag: &str, parent: &str, pairs: &[(&str, &str)]) {
    let attrs = pairs
        .iter()
        .enumerate()
        .map(|(i, &(name, word))| {
            let span = Span::point(1 + i as u32, 2);
            Attr {
                name: name.into(),
                value: value(word, span),
                span,
                written: true,
            }
        })
        .collect::<Vec<_>>();
    let (data, offsets) = choice_input::attributes(&attrs);
    let mut bytes = vec![];
    let code = match check_text_box(tag, (!parent.is_empty()).then_some(parent), &attrs) {
        Ok(()) => 0,
        Err(e) => {
            bytes = format!("{}\0{}", e.id, e.message).into_bytes();
            ((offsets[e.span.line as usize - 1] as u64) << 32) | bytes.len() as u64
        }
    };
    emit(
        "trim_policy",
        &format!("{tag}\0{parent}"),
        &data,
        code,
        &bytes,
    );
}

pub fn run() {
    let trim = ("text-box-trim", "trim-start");
    let cols = ("columns", "2 4px");
    let flex = ("display", "flex");
    for tag in [
        "text", "p", "strong", "em", "span", "view", "button", "unknown",
    ] {
        for parent in ["", "view", "text", "strong", "em", "p", "span"] {
            check(tag, parent, &[trim, cols, flex]);
            check(tag, parent, &[trim]);
        }
    }
    for word in [
        "none",
        "trim-start",
        " NONE ",
        "unset",
        "\u{2003}UNseT\t",
        "normal",
        "?",
        "let",
        "-",
        "none|-",
        "none|?",
        "unset|none",
        "normal|none",
        "cap alphabetic",
        "trim-start cap text",
        "none auto",
        "ideographic",
        "",
    ] {
        for key in ["text-box", "text-box-trim"] {
            check("text", "", &[trim, cols, (key, word)]);
            check("text", "p", &[(key, word), flex]);
        }
    }
    for word in [
        "auto",
        " AUTO ",
        "unset",
        "1",
        "1.5e3",
        "\u{2003}1\t",
        "1\u{a0}auto",
        "1 auto",
        "auto 2",
        "-inf",
        "NaN",
        "0x1",
        "1px",
        "2 10px",
        "auto|2",
        "auto|-",
        "auto|?",
        "-",
        "?",
        "",
    ] {
        check(
            "text",
            "",
            &[trim, ("columns", word), ("column-count", "auto")],
        );
        check(
            "text",
            "",
            &[trim, ("columns", word), ("column-width", "auto")],
        );
        for key in ["column-count", "column-width", "columns"] {
            check("text", "", &[trim, cols, (key, word), flex]);
            check("text", "", &[trim, (key, word)]);
        }
    }
    for word in [
        "grid",
        "inline-grid",
        "inline-flex",
        " flex ",
        "flex",
        "?",
        "-",
        "unset",
        "block",
        "grid|block",
        "block|?",
        "none|-",
        "Flex",
        "",
    ] {
        check("text", "", &[trim, flex, ("display", word)]);
        check("text", "", &[trim, ("display", word), ("unrelated", "?")]);
    }
    check(
        "p",
        "",
        &[trim, ("column-width", "1px"), ("column-count", "3"), flex],
    );
    check(
        "p",
        "",
        &[trim, ("column-count", "3"), ("column-width", "1px"), flex],
    );
    check(
        "p",
        "",
        &[
            cols,
            trim,
            flex,
            ("text-box", "trim-both"),
            ("text-box", "normal"),
        ],
    );
    check("p", "", &[("text-box", "trim-end"), flex, trim]);
    check("p", "", &[]);
}
