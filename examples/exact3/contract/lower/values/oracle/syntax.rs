fn syntax_cases(buf: &mut String) {
    use PropSyntax::*;
    for prop in PropId::ALL {
        let mut names = vec!["x"];
        if tags::prop_ty(prop) == tags::PropTy::Bool {
            names.extend(["aria-", "aria", "Aria-"]);
        }
        if matches!(
            prop,
            PropId::Text | PropId::Decoding | PropId::AccessibilitySort | PropId::MenuOrder
        ) {
            names.extend([
                "preload",
                "crossorigin",
                "controlslist",
                "volume",
                "playbackRate",
                "currentTime",
                "seekforwardOffset",
            ]);
        }
        for name in names {
            let mut bytes = String::new();
            let tag = match prop_syntax(name, prop) {
                Value => 0,
                Atoms => 1,
                ImageHint(w) => {
                    bytes = format!("\0{}", w.join("\0"));
                    2
                }
                Words(w, why) => {
                    bytes = format!("{why}\0{}", w.join("\0"));
                    3
                }
                AriaWords(a, w) => {
                    bytes = format!("{a}\0{}", w.join("\0"));
                    4
                }
                GlassGroup => 5,
                IntersectMargin => 6,
                Symbol => 7,
                Material => 8,
                Role => 9,
                Target => 10,
                StatusBarStyle => 11,
                Detent => 12,
                ParagraphDirs => 13,
                SplitWidth => 14,
                Integer => 15,
                AriaBool => 16,
                Media(k) => {
                    17 + 256
                        * match k {
                            media::Literal::Words(w) if w.contains(&"none") => 0,
                            media::Literal::Words(_) => 6,
                            media::Literal::Controls => 1,
                            media::Literal::Offset => 2,
                            media::Literal::Fraction => 3,
                            media::Literal::Rate => 4,
                            media::Literal::Nonnegative => 5,
                        }
                }
            };
            writeln!(
                buf,
                "prop\t{}\t{}\t{tag}\t{}",
                prop as u32,
                hex(name),
                hex(bytes)
            )
            .unwrap();
        }
    }
    for name in ["card-fill", "separator", "wrong", "", "卡"] {
        let value = format!("-exact-grouped-{name}");
        if exact_kernel_style::style::metrics::named(&value).is_some() {
            writeln!(
                buf,
                "grouped\t{}\t{}",
                hex(name),
                hex(crate::metrics::grouped(name))
            )
            .unwrap();
        }
        let span = Span::point(1, 1);
        for written in [false, true] {
            let a = Attr {
                name: "color".into(),
                value: Expr::Str(value.clone(), span),
                span,
                written,
            };
            let why = crate::metrics::refuse_authored(&a, &a.value, span)
                .err()
                .map(|e| format!("{}\0{}", e.id, e.message))
                .unwrap_or_default();
            writeln!(
                buf,
                "metric\t{}\t{written}\t{}\t{}",
                hex(&value),
                crate::metrics::names(&a.value),
                hex(why)
            )
            .unwrap();
        }
    }
}

fn style_cases(buf: &mut String) {
    use StyleSyntax::*;
    let mut record = |rows: &[StyleId]| {
        let bytes: Vec<_> = rows.iter().map(|r| *r as u8).collect();
        let code = match row_syntax(rows) {
            Value => 0,
            Shorthand => 1,
            Sides => 2,
            FontFamily => 3,
            Motion => 4,
            Grid => 5,
            IntrinsicHeight => 6,
            ContentVisibility => 7,
            ModePins => 8,
            PortableKeywords => 9,
            EnumKeywords => 10,
        };
        writeln!(buf, "style\t{}\t{code}\t{}", hex(bytes), four_sided(rows)).unwrap();
    };
    record(&[]);
    for row in StyleId::ALL {
        record(&[row]);
    }
    for family in box_sides::FAMILIES {
        record(&family);
    }
    for family in crate::shorthands::PAIRS {
        record(&family);
    }
    // Four rows that match no family must scan all ten and stop there;
    // three and five rows take neither table.
    for family in box_sides::FAMILIES {
        let mut reversed = family;
        reversed.reverse();
        record(&reversed);
        record(&family[..3]);
        record(&[family[0], family[1], family[2], family[3], family[0]]);
    }
    record(&[StyleId::Width, StyleId::Height, StyleId::Animation, StyleId::Display]);
    for row in [
        StyleId::Animation,
        StyleId::ContentVisibility,
        StyleId::UserSelect,
        StyleId::Mode,
        StyleId::Width,
        StyleId::GridTemplateRows,
        StyleId::ContainIntrinsicHeight,
    ] {
        for second in [
            StyleId::Height,
            StyleId::Resize,
            StyleId::Animation,
            StyleId::Display,
        ] {
            record(&[row, second]);
        }
    }
}
