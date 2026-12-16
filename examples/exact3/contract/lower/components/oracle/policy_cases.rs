fn policy_cases(out: &mut std::fs::File) {
    use std::io::Write;
    let sample = workload(1, 2);
    let checked = contract_types::check(&sample, crate::is_module_tag).unwrap();
    let types = &checked.types.components[1];
    let empty = BTreeMap::new();
    for name in [
        "margin-top",
        "margin",
        "padding",
        "font-weight",
        "color",
        "font-size",
        "width",
        "flex",
        "background",
        "role",
        "class",
        "visible",
        "value",
        "foo",
        "appearance",
    ] {
        for value in ["gap", "(gap ? \"x\" : \"y\")", "(gap ? 3 : 2)"] {
            let src = format!(
                "component App\n  props\n    gap: number\n  view\n    column {name}={value}\n"
            );
            let file = contract_syntax::parse(&src).unwrap();
            let c = &file.components[0];
            let mut rows = StyleRows::new();
            let refused = literal_inputs(c, types, &file, &|| &empty, &mut rows);
            let expected = if refused {
                1
            } else {
                rows.values().next().map_or(0, |v| if v.2 { 4 } else { 3 })
            };
            let mut facts = Vec::new();
            literal_facts(
                c,
                types,
                &file,
                &|| &empty,
                &mut StyleRows::new(),
                |mode, flags, family| {
                    facts.push([mode, flags, family]);
                    0
                },
            );
            assert_eq!(facts.len(), 1);
            writeln!(
                out,
                "literal\t{}\t{}\t{}\t{expected}",
                facts[0][0], facts[0][1], facts[0][2]
            )
            .unwrap();
        }
    }
}
