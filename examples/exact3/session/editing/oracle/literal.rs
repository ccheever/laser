fn literal_case(path: &Path, source: &str, property: &str) {
    let path = path.canonicalize().unwrap();
    let (plan, map) = contract::compile_path_mapped(&path).unwrap();
    let file = contract_syntax::parse(source).unwrap();
    let compiled = Compiled {
        plan: &plan,
        map: &map,
    };
    let (head, attr) = nodes(&file)
        .find_map(|node| match node {
            Node::Element { attrs, span, .. } => attrs
                .iter()
                .find(|a| a.name == property && a.written)
                .map(|a| (*span, a)),
            _ => None,
        })
        .unwrap();
    let Some(contract_lower::tags::AttrTarget::Styles(rows)) =
        contract_lower::style_names::lookup(property)
    else {
        panic!("{property}")
    };
    let input = EditLiteral::new(&compiled, &path, head, attr, rows);
    let (words, bytes) = edit_views(&plan);
    let derives = edit_derives(&plan);
    let theme = edit_theme(&plan);
    let got = compiled.literal(&path, head, attr, rows);
    let mut other = attr.clone();
    other.span.col += 1;
    let moved = compiled.literal(&path, head, &other, rows);
    let absent = compiled.literal(&path, Span::point(500, 500), attr, rows);
    println!(
        "{}",
        serde_json::json!([
            "bound",
            words,
            bytes,
            derives,
            theme,
            input.sites,
            input.fields,
            input.origins,
            input.names,
            property,
            input.written,
            got,
            moved,
            absent
        ])
    );
}
