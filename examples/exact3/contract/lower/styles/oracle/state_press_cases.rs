use super::*;
include!("state_press_body.rs");
include!("state_press_input.rs");

fn sample(key: &str, target: &Expr, base: &[Attr]) {
    let row = Attr {
        name: key.into(),
        value: target.clone(),
        written: true,
        span: Span::point(42, 7),
    };
    let value = press_value(target);
    let mut data = (value.len() as u32).to_le_bytes().to_vec();
    data.extend(value);
    data.extend(press_base(base));
    match press_row(&row, base) {
        Ok(result) => {
            assert_eq!(result.span, row.span);
            assert_eq!(result.value.span(), row.value.span());
            assert_eq!(result.name, key);
            assert!(result.written);
            emit("state_press", key, &data, 1, &press_value(&result.value));
        }
        Err(e) => {
            assert_eq!(e.span, row.span);
            emit(
                "state_press",
                key,
                &data,
                3,
                format!("{}\0{}", e.id, e.message).as_bytes(),
            );
        }
    }
}
pub fn run() {
    let span = Span::point(2, 11);
    let row = |key: &str, value: Expr| Attr {
        name: key.into(),
        value,
        written: false,
        span,
    };
    let text = |word: &str| Expr::Str(word.into(), span);
    let mut values = vec![Expr::Ident("var".into(), span), Expr::None(span)];
    for n in [
        0.0,
        -0.0,
        1.0,
        -3.0,
        1.25,
        0.0004,
        f64::MAX,
        f64::MIN_POSITIVE,
    ] {
        values.push(Expr::Number(n, span));
    }
    for word in [
        "none",
        "\u{2003} none \t",
        "1.0",
        " -2.500 ",
        "1e-2",
        "0",
        "NONE",
        "",
        "2px",
        "x",
        "1e-400",
    ] {
        values.push(text(word));
    }
    let old = row("scale", text("0"));
    let other = row("opacity", text("junk"));
    for target in &values {
        for own in &values {
            let own = row("scale", own.clone());
            sample("scale", target, &[old.clone(), own, other.clone()]);
        }
        sample("scale", target, &[]);
        sample("scale", target, std::slice::from_ref(&other));
        sample("opacity", target, std::slice::from_ref(&old));
        sample("Scale", target, std::slice::from_ref(&old));
    }
    for word in ["NaN", "Inf", "-infinity", "1e400", "5e-324", "-0.00"] {
        sample("scale", &text(word), &[row("scale", text("2"))]);
        sample("scale", &text("-0.125"), &[row("scale", text(word))]);
    }
}
