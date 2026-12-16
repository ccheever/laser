fn edit_cases(buf: &mut String) {
    for (name, words, colour) in [
        (
            "background-color",
            &[
                "-exact-system-grouped-background",
                "-exact-system-fill",
                "-exact-system-background",
                "-apple-system-fill",
                "-exact-secondary-labels",
                "-exact-canvas",
                "-exact-system-gray6",
                "-exact-tint-background",
            ][..],
            true,
        ),
        (
            "color",
            &[
                "-exact-tint",
                "-exact-accent",
                "-exact-tint-color",
                "light-dark(-exact-tint, #fff)",
                "-exact-system-red",
                "-exact-platform-color(ios tintColor, #fff)",
                "var(--exact-label, red)",
                "-exact-text",
                "é\u{2003}LABEL",
                "-apple-system-blue",
                "label(red)",
                "-exact-",
                "-EXACT-label",
                "-exact-system-accent-background",
                "-exact-labe\x7f",
                "-exact-labél",
                "-EXACT-SYSTEM-TINT",
                "-apple-system-",
                "-exact-system-",
                "red\u{85}-exact-tint",
                "a\u{a0}secondary-label",
                "-exact-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "(-exact-tint)",
                "-exact-tint(",
                "  ",
                "Secondary-Label",
                "-exact-tint,-exact-accent",
                "-apple-system-label",
                "-exact-ssecondary-label",
                "-exact-secondray-label",
                "-exact-label\u{2028}x",
                "\u{feff}-exact-tint",
                "-exact-a",
                "-exact-system-labe",
                "-exact-tint-backgroun",
                "-exact-system-system-red",
                "-apple-system-accentcolor",
                "-exact-ACCENTCOLOR",
                "-exact-label)",
                "-exact-label",
                "-exact-label(",
                "-exact-label)x",
                "-exact-tint)",
                "-apple-system",
                "-apple-system-a",
                "-APPLE-SYSTEM-ACCENTCOLOR",
            ],
            true,
        ),
        ("border", &["1px solid -exact-tint"], true),
        (
            "other",
            &["-exact-continuous", "secondary-label", "-exact-tint", ""],
            false,
        ),
    ] {
        for word in words {
            let edit = edits::role_hint(word, colour);
            let clause = edit.as_ref().map(|e| e.clause()).unwrap_or_default();
            let lead = edit
                .as_ref()
                .map(|e| e.lead(name, word))
                .unwrap_or_default();
            let shifted = edit
                .map(|e| e.shifted(2).lead(name, &format!("x {word}")))
                .unwrap_or_default();
            writeln!(
                buf,
                "role\t{}\t{}\t{colour}\t{}\t{}\t{}",
                hex(name),
                hex(word),
                hex(lead),
                hex(clause),
                hex(shifted)
            )
            .unwrap();
        }
    }
    for (name, row, words) in [
        (
            "line-height",
            StyleId::LineHeight,
            &[
                "28", "1.4", "4", "3.999", "-0", " -0.0 ", "-", "--0", "+0", "-3", "-1.4", "0",
                ".5", "1.", " 1.4 ", "1e5", "+2", "0.0.0", "𐅊", "",
                "-0e0", "\u{a0}1.4", "1e309", "NaN", "inf", "-.5", "00",
                "3.99999999999999999", "0x10", "\u{2003}4", "4\t", "-4e-400",
            ][..],
        ),
        (
            "font-weight",
            StyleId::FontWeight,
            &["bold", "normal", "700", "BOLD", "400.5"],
        ),
        (
            "font-size",
            StyleId::FontSize,
            &[" MAX(1pt)", "min(", "ClAmP()", "calc(aa)", "10px"],
        ),
        (
            "display",
            StyleId::Display,
            &[
                "inline",
                "inline-flex",
                "inline-grid",
                "inline-block",
                " list-item ",
                "grid",
            ],
        ),
        (
            "color",
            StyleId::TextColor,
            &[
                "-exact-tint",
                "-exact-tint-background",
                "label",
                "-exact-bad-role",
                "color-mix(",
                "color-mix(in srgb, red, blue)",
                "color-mix(foo) color-mix(in srgb, #fff, #000)",
                "1px color-mix(in srgb, rgb(1 2 3), #000)",
            ],
        ),
    ] {
        for s in words {
            let (err, e) = if name == "color" {
                (1, StyleValueError::BadColor { style: row })
            } else {
                (
                    2,
                    StyleValueError::WrongKind {
                        style: row,
                        expected: "",
                    },
                )
            };
            let result =
                edits::value_edit(name, &Expr::Str(s.to_string(), Span::default()), &[row], &e)
                    .unwrap_or_default();
            let probe = s.trim().parse::<f64>().map_or(0, |x| {
                1 + StyleProps::default()
                    .set_dynamic(row, &StyleValue::Number(x))
                    .is_err() as u8
            });
            let mut folds = Vec::new();
            for mix in [
                "color-mix(in srgb, red, blue)",
                "color-mix(foo)",
                "color-mix(in srgb, #fff, #000)",
                "color-mix(in srgb, rgb(1 2 3), #000)",
            ] {
                if s.contains(mix) {
                    let design = format!("forma t\n\ntheme\n  mixed = {mix}\n");
                    folds.push(
                        exact_forma::parse(&design).is_ok_and(|d| {
                            exact_forma::check_design(d, &crate::theme::vocab()).is_ok()
                        }) as u8,
                    );
                }
            }
            writeln!(
                buf,
                "edit\t{}\t{}\t{err}\t{}\t{}\t{}",
                hex(name),
                hex(s),
                hex(folds),
                hex([probe]),
                hex(result)
            )
            .unwrap();
        }
    }
}
