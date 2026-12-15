fn probe_styles(out: &mut Vec<serde_json::Value>) {
    use exact_kernel_style::StyleId;
    use exact_plan::{BindingKind, BindingsRow};
    for id in 0..=300u16 {
        let Some(style) = StyleId::from_bit(id.into()) else {
            continue;
        };
        for (tag, written, motion, pointer) in [
            ("div", true, false, false),
            ("pattern", false, true, false),
            ("option", false, false, false),
            ("hr", false, true, false),
            ("hr", true, true, true),
        ] {
            let b = BindingsRow {
                kind: BindingKind::Style,
                id,
                expr: Code { offset: 0, len: 0 },
                written,
            };
            let linked = crate::projection::STYLES
                .iter()
                .any(|(s, ..)| *s as u16 == id);
            let flags = written as u32
                | (((tag == "option") as u32) << 1)
                | (((tag == "hr") as u32) << 2)
                | (((tag == "pattern") as u32) << 3)
                | ((motion as u32) << 4)
                | ((linked as u32) << 5)
                | ((pointer as u32) << 6);
            let translation = matches!(
                style,
                StyleId::Translate | StyleId::TranslatePercent | StyleId::TranslateZ
            );
            let policy = if crate::mode::pin(&b)
                || style == StyleId::RotateAxis
                || crate::projection::styles::part(style).is_some()
                || !crate::projection::nodes::keep_style(tag, b.id, b.written)
            {
                0
            } else if tag == "pattern" && crate::projection::styles::pattern_length(style) {
                1
            } else if translation && !motion && style != StyleId::Translate {
                0
            } else if (!translation || motion) && !linked {
                if motion {
                    3
                } else {
                    2
                }
            } else if pointer {
                4
            } else {
                5 + 8 * (style == StyleId::BackgroundColor) as u32
                    + 16 * (motion
                        && matches!(
                            style,
                            StyleId::Rotate | StyleId::Scale | StyleId::Opacity | StyleId::Height
                        )) as u32
                    + 32 * (style == StyleId::Translate && !motion) as u32
                    + 64 * (style == StyleId::Transition) as u32
                    + 128 * (style == StyleId::TextColor) as u32
            };
            out.push(serde_json::json!([16, id, flags, [], policy]));
        }
    }
    for s in [
        "",
        "12px",
        "  1 2\t",
        "1 2 3",
        "1\u{b}2 3",
        "1 %",
        "true",
        "{}",
        r#""abc""#,
        r#""\uD834\uDD1E""#,
        r#""\uD834""#,
        r#""\q""#,
        "\n\"🐾\" \r",
        "\"a\"x",
        "\"\0\"",
    ] {
        out.push(serde_json::json!([17, 0, s, [], css_flags(s)]));
    }
}

fn css_flags(s: &str) -> u32 {
    serde_json::from_str::<String>(s).is_ok() as u32
        + 2 * (s.split_ascii_whitespace().count() <= 2 && !s.contains('%')) as u32
}
