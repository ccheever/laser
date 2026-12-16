fn css_case(property: &str, value: &str) {
    use exact_kernel_style::{
        style::{metrics, sides},
        StyleProps, StyleValue,
    };
    let Some(contract_lower::tags::AttrTarget::Styles(rows)) =
        contract_lower::style_names::lookup(property)
    else {
        panic!("{property}")
    };
    let expected = style_text(value, rows);
    let mut replies = vec![];
    let mut style = StyleProps::default();
    let mut attempt = |s: &str| {
        let start = s.as_ptr() as usize - value.as_ptr() as usize;
        for row in rows {
            let item = StyleValue::Text(s.into());
            let effective = metrics::text(s).unwrap_or(s);
            let result = if item.unsets(*row) {
                0
            } else if style.set_dynamic(*row, &item).is_ok() {
                1
            } else {
                2
            };
            replies.push((start, start + s.len(), row.bit(), effective.to_owned(), result));
            if result == 2 {
                return false;
            }
        }
        true
    };
    if !attempt(value) && rows.len() > 1 {
        for part in sides::values(value) {
            if !attempt(part) {
                break;
            }
        }
    }
    let bits = rows.iter().map(|r| r.bit()).collect::<Vec<_>>();
    println!(
        "{}",
        serde_json::json!(["css", property, value, bits, replies, expected])
    );
}

fn css_cases() {
    for prop in [
        "color",
        "margin",
        "gap",
        "font-size",
        "text-shadow",
        "opacity",
    ] {
        for value in [
            "",
            "unset",
            "inherit",
            "normal",
            "currentColor",
            "CanvasText",
            "red",
            "2px",
            "2px 6px",
            "2px calc(5px + 1px)",
            "4px ,",
            " 2px\t6px ",
            "0 0 1px AccentColorText",
            "1.5em",
            "var(--exact-accent, red)",
            "none",
        ] {
            css_case(prop, value);
        }
    }
    for prop in [
        "stroke-width",
        "stroke-dashoffset",
        "shape-margin",
        "font-size",
        "font-stretch",
        "-webkit-text-stroke-width",
        "outline-width",
        "outline-offset",
        "letter-spacing",
        "text-indent",
        "border-spacing",
        "perspective",
        "-exact-symbol-value",
    ] {
        value_case(prop, "1.5em");
    }
    for value in [
        "-3.00",
        "-0.5000",
        "+0.3333333333333333",
        "1.e3",
        "1e-10",
        "+2.0",
        "1e+20",
        "1e-31",
        "-10.0e3",
    ] {
        value_case("opacity", value);
    }
}
