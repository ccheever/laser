#[test]
fn capture_fe_generate() {
    let mut rows = Vec::new();
    let designs: Vec<String> = serde_json::from_str(include_str!("designs.json")).unwrap();
    for src in designs {
        let f = exact_forma::check(&src, &contract_lower::forma_vocab()).unwrap();
        let source = "app.forma";
        let data = packet(&f, source);
        for (key, output) in [
            ("forma_gen_typescript", typescript(&f, source)),
            ("css", css(&f)),
            ("forma_gen_rust", rust(&f, source)),
            ("swift", swift(&f, source)),
            ("kotlin", kotlin(&f, source)),
            ("admitted", admitted(&f).err().unwrap_or_default()),
        ] {
            rows.push((
                "fe_selected",
                folding_fields(&f, source, key),
                output.clone(),
            ));
            rows.push((key, data.clone(), output));
        }
    }
    let mut f = exact_forma::check(
        "forma t\n\ntheme\n  a = #111\n  b = #222\n  c = #333\n",
        &contract_lower::forma_vocab(),
    )
    .unwrap();
    for names in [
        ["param.h.User.id", "param.x.User.id", "User-id"],
        ["__proto__", "42", "2abc"],
        ["aB", "a-b", "a.b"],
        ["x_1", "X_1", "x.1"],
        ["İ.ß", "é\n\"\\", "Σ"],
    ] {
        for (token, name) in f.tokens.iter_mut().zip(names) {
            token.name = name.into();
        }
        for (key, answer) in [
            ("admitted", admitted(&f).err().unwrap_or_default()),
            ("forma_gen_typescript", typescript(&f, "design.forma")),
            ("swift", swift(&f, "design.forma")),
        ] {
            rows.push((
                "fe_selected",
                folding_fields(&f, "design.forma", key),
                answer,
            ));
        }
        let data = packet(&f, "design.forma");
        rows.push((
            "admitted",
            data.clone(),
            admitted(&f).err().unwrap_or_default(),
        ));
        rows.push((
            "forma_gen_typescript",
            data.clone(),
            typescript(&f, "design.forma"),
        ));
        rows.push(("swift", data, swift(&f, "design.forma")));
    }
    crate::fe::save("generate.json", rows);
}
