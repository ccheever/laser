fn style_plan() -> (exact_plan::Plan, contract::SourceMap) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("app.contract");
    std::fs::write(
        &path,
        "component App\n  view\n    text \"Hi\" testId=\"t\" width=\"auto\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.path().join("app.forma"),
        "forma keyword\ntheme\n  auto: length = 12px\n",
    )
    .unwrap();
    let (plan, map) = contract::compile_path_mapped(&path).unwrap();
    assert!(plan
        .theme
        .iter()
        .any(|token| plan.str(token.name) == "auto"));
    (plan, map)
}

fn style_cases() {
    use exact_kernel_style::StyleId;
    let (plan, map) = style_plan();
    let compiled = Compiled {
        plan: &plan,
        map: &map,
    };
    let mut cases = Vec::new();
    for id in [
        StyleId::Width,
        StyleId::Opacity,
        StyleId::TextColor,
        StyleId::BoxShadow,
        StyleId::TextShadow,
    ] {
        for text in [
            "auto",
            "Auto",
            " AUTO ",
            "auto()",
            "a.λauto",
            "autoprefix",
            "other-auto",
            "-auto",
            "auto-",
            "12px",
            "auto x",
            "url(#auto)",
            "url(auto)",
            "éauto",
            "calc(auto + 1px)",
            "sm",
            "xs",
            "space.xs",
            "-exact-accent",
            "CanvasText",
            "var(--exact-accent-text, accentcolortext)",
            "0 1px 5px CanvasText",
            "rgb(3,4,5)",
            "a\u{2002}CanvasText",
            "url(#brand)",
            "plain",
            "",
        ] {
            cases.push((id.bit(), text, compiled.reads_style_name(text, id)));
        }
    }
    println!(
        "{}",
        serde_json::json!(["styles", edit_theme(&plan), cases])
    );
}

#[cfg(adapted)]
mod style_original {
    include!("compiled.rs");
    include!("stock_style.rs");
    pub(super) fn check(
        compiled: &Compiled<'_>,
        text: &str,
        id: exact_kernel_style::StyleId,
    ) -> bool {
        compiled.reads_style_name(text, id)
    }
}

#[cfg(adapted)]
pub fn generated_styles() -> usize {
    use exact_kernel_style::StyleId;
    let (plan, map) = style_plan();
    let compiled = Compiled {
        plan: &plan,
        map: &map,
    };
    let stock = style_original::Compiled {
        plan: &plan,
        map: &map,
    };
    let mut seed = 0x9aafe12861123u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 16) as usize
    };
    let choices = [
        "",
        " ",
        "\n",
        "\t",
        "\u{2002}",
        "\u{00a0}",
        ".",
        "auto",
        "AUTO",
        "(",
        ")",
        "\0",
        "CanvasText",
        "var(--exact-",
        "accent",
        "LinkText",
        "x",
        "/",
        "-",
        "calc(",
        "a1",
        "é",
        "sm",
        "xs",
        "space.xs",
        "auto.",
        "#",
        "url(#",
        "auto-",
        "_",
        "12px",
        "x07",
        "Text",
        "Em",
        "(",
        ")",
        ",",
        "\r",
        "bold",
        "-exact-",
        "猫",
    ];
    let rows = [
        StyleId::Width,
        StyleId::TextColor,
        StyleId::TextShadow,
        StyleId::Opacity,
        StyleId::BoxShadow,
    ];
    let mut count = 0;
    for _ in 0..1_000_000 {
        let row = rows[next() % rows.len()];
        let mut text = String::new();
        for _ in 0..next() % 14 {
            text.push_str(choices[next() % choices.len()]);
        }
        let expected = style_original::check(&stock, &text, row);
        assert_eq!(
            compiled.reads_style_name(&text, row),
            expected,
            "{} {text:?}",
            row.bit()
        );
        count += 1;
    }
    count
}
