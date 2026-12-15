fn single(own: &[&str], declared: &[&str]) {
    let list = |keys: &[&str]| {
        keys.iter()
            .enumerate()
            .map(|(i, &s)| {
                let at = Span::point(i as u32 + 1, 4);
                Attr {
                    name: s.into(),
                    value: Expr::None(at),
                    span: at,
                    written: i % 2 == 0,
                }
            })
            .collect::<Vec<_>>()
    };
    let mut node = list(own);
    for a in &mut node {
        if a.name == "class" {
            a.value = Expr::Ident("A".into(), a.span);
        }
    }
    let at = Span::point(42, 1);
    node.push(Attr {
        name: "class".into(),
        value: Expr::Ident("A".into(), at),
        span: at,
        written: true,
    });
    let class = list(declared);
    let mut bytes = wire::names(&node);
    let cut = bytes.len();
    bytes.extend(wire::names(&class));
    let lookup = |key: &str| {
        assert_eq!(key, "A");
        Some(class.as_slice())
    };
    let (label, rows) = rows_mapped(&node, &lookup, &[], None, None)
        .unwrap()
        .unwrap();
    assert_eq!(label, "A");
    let expected = rows
        .iter()
        .map(|r| r.span.line as u8 - 1)
        .collect::<Vec<_>>();
    emit("class_single", "", &bytes, cut as u64, &expected);
}
fn singles() {
    for declared in [
        &["x", "x", "y", "x", "é", "e", "width", "w", "x"][..],
        &["class", "width", "width", "é", "color", "color"],
        &["border", "border-color", "border-top-color"],
        &["", ":hover color", "color", ":hover color"],
        &["margin", "margin-top", "margin-block", "height", "width"],
        &["é", "e", "𝔸", "A", "é", "a"],
        &["x"],
        &[],
    ] {
        for mask in 0..(1 << declared.len().min(6)) {
            let keys: Vec<_> = declared
                .iter()
                .copied()
                .enumerate()
                .filter(|(i, _)| (1 << i) & mask != 0)
                .map(|(_, key)| key)
                .collect();
            single(&keys, declared);
        }
    }
}
