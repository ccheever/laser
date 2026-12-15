use super::*;
pub(crate) mod theme {
    pub(crate) mod scan {include!("dotted.rs");}
    use contract_syntax::Span;
    use exact_forma as forma;
    include!("entry.rs");
    use contract_syntax::Expr;
    include!("leaves.rs");
    // Fixture responses from the theme producer, keyed by authored name.
    pub fn measure_values(cx: &crate::cx::LowerCx, name: &str) -> Option<(forma::Kind,Vec<String>)> {
        cx.get(name.trim()).cloned()
    }
}
mod type_rows {
    use super::*;
    use exact_kernel_style::style::theme::typeface;
    include!("type_rows.rs");
    pub fn get(text: &str) -> Option<Vec<StyleId>> {
        longhands(text)
    }
}
mod lengths {
    include!("lengths.rs");
    pub fn widths(text: &str) -> [Option<f64>; 2] {
        [line_width(text), px(text)]
    }
    pub fn measure(text: &str) -> Option<String> {
        px_or_em(text)
    }
}
mod frames {
    include!("frame_tokens.rs");
}

pub fn run() {
    let words = [
        "", "0", "+0", "-0", "-0.0", " 0 ", "1", "-3", "0.1", "-1.25", "1e10", "01", "NaN",
        "infinity", "1e400", "inf", "+inf", "-inf", "1.", "+.5", "1.e2", "1e", "1e-3", "1e-324",
        "1.5e-200", "1.79e308", " 1", "1 ", "1x", "١٢", "\u{85}0",
    ];
    let mut input = [
        "thin", "Thick", "medium", "thick", " thin ", "0", "0px ", " 3px ", "0em ", " 4em", "1PX",
        "١px", "-0px", "-0em", "0\0px",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect::<Vec<_>>();
    for s in words {
        for suffix in ["px", "em", "rem"] {
            input.push(format!("{s}{suffix}"));
        }
    }
    for value in input {
        for (kind, num) in ["line_width", "px"]
            .into_iter()
            .zip(lengths::widths(&value))
        {
            emit(
                kind,
                &value,
                &[],
                num.map(f64::to_bits).unwrap_or(u64::MAX),
                &[],
            );
        }
        let out = lengths::measure(&value);
        emit(
            "measure",
            &value,
            &[],
            out.is_some() as u64,
            out.unwrap_or_default().as_bytes(),
        );
    }
    for prefix in [
        "",
        "italic ",
        "700 ",
        "italic 700 ",
        "700 italic ",
        "italic italic ",
        "65535 ",
        "65536 ",
        "+50 ",
        "-1 ",
        "bold ",
        "1 2 ",
    ] {
        for size in [
            "",
            "1px",
            ".5EM/a",
            "1e2REM/1.5",
            "InfPX",
            "-exact-headline",
            "-APPLE-SYSTEM-body/",
            "10px/abc/2",
            "14",
            "NaNpx",
            "PX",
            "0px/",
        ] {
            for family in ["", "\u{a0}Arial, serif"] {
                let value = format!(" \t{prefix}{size}{family}  ");
                let out = type_rows::get(&value);
                let ids: Vec<_> = out.iter().flatten().map(|id| *id as u8).collect();
                emit("type_rows", &value, &[], out.is_some() as u64, &ids);
            }
        }
    }
    let mut entries = vec![];
    for (name, role, value, vary) in [
        ("chip", Some("Canvas"), "#aa", false),
        ("Canvas", None, "wrong", true),
        (
            "light-dark(chip, #fff)",
            None,
            "light-dark(red, white)",
            false,
        ),
        ("accent", Some("LinkText"), "red", true),
        ("", Some(""), "bad", true),
        ("chip", Some("chíp"), "dup", false),
        ("blank", None, "", false),
        ("nested", None, "chip", false),
    ] {
        entries.push(theme::ThemeEntry {
            inherited: false,
            name: name.into(),
            role: role.map(String::from),
            value: value.into(),
            slices: if vary { vec!["blue".into()] } else { vec![] },
            kind: exact_forma::Kind::Color,
            span: Span::default(),
        });
    }
    for theme in [&entries[..0], &entries[..1], &entries[..]] {
        let mut stream = Stream::new();
        for item in theme {
            stream.push(&item.name, &Expr::Str(item.value.clone(), Span::default()));
            stream.push(
                item.role.as_deref().unwrap_or(""),
                &Expr::Bool(!item.slices.is_empty(), Span::default()),
            );
        }
        for input in [
            "",
            " ",
            ",, ,",
            "chip",
            "chip,",
            "chip chip",
            "chíp , chip",
            "nested",
            "blank",
            "Canvas,blank ,,,",
            "chip\t\u{2003}Canvas",
            "chip\u{b}Canvas",
            "accent",
            "LinkText",
            "chip,accent,LinkText",
            "LinkText accent",
            "light-dark(chip, #fff)",
            "rgb(0, 0, chip) chip",
            "chip ) chip",
            "x((chip, chip) chip) chip",
            "(chip , chip",
            "chip\0chip",
            "chip,Canvas 9px rgb(0, 0, 0)",
            "CHIP",
        ] {
            let (status, out) = match frames::tokens(input, theme) {
                Ok(s) => (0, s),
                Err(e) => (1, e),
            };
            emit("tokens", input, &stream.data, status, out.as_bytes());
        }
    }
}
