fn denied_cases() {
    use contract_lower::anatomy::slot::denied;
    let mut check = |row: &str, value: &str, reply: u32, det: &str| {
        let why = denied(row, value).unwrap_or_default();
        println!("deny\t{row}\t{value}\t{reply}\t{det}\t{why:?}");
    };
    for (row, values) in [
        (
            "visibility",
            "hidden|collapse| HiDdEn | CoLlApSe |visible|inherit|initial|unset|revert|none|?|  |\u{2003}visible\u{a0}",
        ),
        (
            "display",
            "none|NONE|flex|inline-flex|block|inline|inline-block|grid|inline-grid|contents|flow-root|list-item|inherit|initial|unset|revert|hidden",
        ),
        ("popover", "auto|?|false|"),
        ("unknown", "?|0|none"),
        ("Display", "none"),
    ] {
        for v in values.split('|') {
            check(row, v, 0, "0.0");
        }
    }
    for row in ["hidden", "inert", "aria-hidden"] {
        for v in ["", "false", "true", "False", "TRUE", "0", "?"] {
            check(row, v, 0, "0.0");
        }
    }
    for row in [
        "scale",
        "opacity",
        "width",
        "height",
        "max-width",
        "max-height",
        "line-height",
        "font-size",
    ] {
        for v in [
            "0", "-0", "+1.", "0.01", "-.5", "1e-9", "-1", "lib.gap", "?", "AUTO", "1px",
            "1e-5000", "1e", "1E+1PX",
        ] {
            check(row, v, 0, "0.0");
        }
    }
    for v in [
        "",
        "auto",
        "none",
        "normal",
        "inherit",
        "initial",
        "unset",
        "revert",
        "max-content",
        "min-content",
        "fit-content",
        "stretch",
        "full",
        "1ex",
        "0em",
        "0%",
        "-2.5vw",
        ".",
        "px",
        "e10",
        "1e+",
        "1 e",
        "-0.Q",
        "1e350",
        "-1e350",
        "-1E-350",
        "1e-323",
        "1e-324",
    ] {
        check("opacity", v, 0, "0.0");
    }
    for unit in [
        "%", "px", "em", "rem", "ch", "lh", "vw", "vh", "vmin", "vmax", "svh", "lvh", "dvh", "svw",
        "lvw", "dvw", "pt", "pc", "in", "cm", "mm", "q",
    ] {
        check("width", &format!("0{unit}"), 0, "0.0");
        check("height", &format!("1{}", unit.to_uppercase()), 0, "0.0");
    }
    for (v, r, d) in [
        ("scale(1, 0)", 4, "0.0"),
        ("matrix(1 2 2 4 0 0)", 4, "0.0"),
        ("scale(2)", 4, "4.0"),
        ("invalid", 0, "0.0"),
    ] {
        check("transform", v, r, d);
    }
    check("font-size", "-apple-system-body", 1, "0.0");
    check("width", "calc(1px - 1px)", 2, "0.0");
}
