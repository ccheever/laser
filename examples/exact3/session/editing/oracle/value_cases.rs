fn value_case(property: &str, value: &str) {
    use contract_lower::{style_names::lookup, tags::AttrTarget};
    let rows = match lookup(property) {
        Some(AttrTarget::Styles(rows)) => rows,
        _ => &[][..],
    };
    let bits = rows.iter().map(|x| x.bit()).collect::<Vec<_>>();
    #[cfg(adapted)]
    {
        let actual = edit_styles(property).unwrap_or_default();
        assert_eq!(actual, rows, "{property}");
    }
    let css = !bits.is_empty() && style_text(value, rows);
    let mut typed = false;
    let token = if bits.is_empty() {
        String::new()
    } else {
        match literal(property, rows, value) {
            Ok(text) => {
                typed = true;
                text
            }
            Err(Refusal::Type(message)) => message,
            Err(other) => panic!("unexpected refusal: {other:?}"),
        }
    };
    assert_eq!(
        valid_offer(property, &StyleChange::Set(value.into())),
        typed
    );
    assert!(!valid_offer(property, &StyleChange::Remove));
    println!(
        "{}",
        serde_json::json!(["format", property, value, bits, css, typed, token])
    );
}

#[cfg(adapted)]
mod original_value {
    use super::*;
    include!("stock_value.rs");
    pub(super) fn token(
        property: &str,
        rows: &[exact_kernel_style::StyleId],
        value: &str,
    ) -> Result<String, Refusal> {
        literal(property, rows, value)
    }
}

#[cfg(adapted)]
pub fn generated_values() -> usize {
    use contract_lower::{style_names::lookup, tags::AttrTarget};
    let keys = [
        "width",
        "gap",
        "padding",
        "margin-top",
        "opacity",
        "font-size",
        "stroke-width",
        "color",
        "text-shadow",
        "align-items",
        "background-color",
        "box-shadow",
        "font-stretch",
        "rotate",
        "letter-spacing",
        "height",
    ];
    let samples = [
        "",
        " ",
        "uNsET",
        "\n",
        "\r",
        "undefined",
        "auto",
        "0px",
        "24.5em",
        "red",
        "#0ab",
        "🌿",
        "+.8",
        "NaN",
        "inf",
        "0.1e9999",
        "2px 6px",
        "CanvasText",
        "rgb(0,0,0)",
        "12a",
        "1.5",
        "1.e-1",
        "3e9",
        "2e0",
        "-.008",
        "2%",
        "123_456",
        "0.5\n",
        "42 ",
        "inherit",
    ];
    let mut seed = 0x70e231b94u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut checked = 0;
    for _ in 0..1_000_000 {
        let property = keys[next() as usize % keys.len()];
        let from_rust = match lookup(property) {
            Some(AttrTarget::Styles(rows)) => rows,
            _ => &[][..],
        };
        let from_k = edit_styles(property).unwrap_or_default();
        assert_eq!(from_rust, from_k, "{property}");
        let v = next();
        let value = match v % 9 {
            0 => format!("{}e{}", v as i32, (next() % 670) as i32 - 340),
            1 => format!("{:?}", f64::from_bits(next())),
            2 => format!("+{}", (v >> 17) as u16),
            3 => format!("{}.{}", v as i16, next() % 10000),
            4 => format!("{}px", v as i16),
            _ => samples[next() as usize % samples.len()].to_owned(),
        };
        if !from_rust.is_empty() {
            assert_eq!(
                literal(property, &from_k, &value),
                original_value::token(property, from_rust, &value),
                "{property} {value:?}"
            );
        }
        checked += 1;
    }
    checked
}
