// Exercise a single longhand through the linked lowerer. Restrict the
// observation to D1 since some expressions also fail style validation.
fn literal_cases() {
    for text in [
        "0",
        "-0px",
        "2px",
        "transparent",
        "space.md",
        "radius.md",
        "-exact-hairline",
        "calc(space.md * (1 + 2))",
        "calc(space.md * calc(1 + 2))",
        "calc(50%)",
        "calc(100% - space.md)",
        "calc(space.md + 0px)",
        "calc(space.md + 1px)",
        "calc(1 + 2)",
        "min(2, space.md)",
        "color-mix(in srgb, CanvasText 60%, transparent)",
        "light-dark(CanvasText, currentColor)",
        "auto",
        "inherit",
        "initial",
        "unset",
        "none",
        "#ff0000",
        "max(space.md, 1px)",
        "clamp(0px, space.md, space.md)",
        "CALC(space.md/2)",
        "-12",
        "0.0px",
        "calc(0px + 0px)",
        "light-dark(transparent, white)",
        "color-mix(in srgb, CanvasText 20%, white)",
        "color-mix(in srgb, transparent, currentcolor)",
    ] {
        let source =
            format!("component App:\n  view\n    column margin-top=\"{text}\"\n      text \"a\"\n");
        let mut file = contract_syntax::parse(&source).unwrap();
        let id = "lib/cards#App";
        file.library.push(id.into());
        file.library_packages.push("lib".into());
        file.components[0].params.identity = Some(id.into());
        let checked =
            contract_types::check_all(&file, false, contract_lower::tags::style, None).unwrap();
        let analysis = contract_analyze::check(&checked).unwrap();
        let errors = contract_lower::lower_all(
            &checked,
            &analysis,
            None,
            false,
            contract_lower::Profile::Web,
            None,
        )
        .err()
        .unwrap_or_default();
        let n = errors
            .iter()
            .filter(|e| e.id == "lower-library-literal")
            .count();
        assert!(n <= 1, "{text} {errors:?}");
        if text == "2px" {
            assert_eq!(n, 1, "{errors:?}");
        }
        println!("literal\t{text}\t{n}");
    }
}
