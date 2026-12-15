// Original rows_mapped supplies the output order, leading span and
// expression occurrences. The choice service records its span inputs.
fn pair_sample(pattern: &str, split: usize, grouped: bool, own: &[&str]) {
    let span = Span::point(94, 2);
    let id = |name: &str| Expr::Ident(name.into(), span);
    let attr = |name: &str, value| Attr {
        name: name.into(),
        value,
        span,
        written: true,
    };
    let mut attrs: Vec<_> = own.iter().map(|name| attr(name, id("own"))).collect();
    attrs.push(attr(
        "class",
        Expr::Ternary(
            Box::new(id("cond")),
            Box::new(id("A")),
            Box::new(id("B")),
            span,
        ),
    ));
    let all: Vec<_> = pattern
        .chars()
        .enumerate()
        .map(|(i, ch)| {
            let name = match ch.to_ascii_lowercase() {
                'w' => "width",
                'c' => "color",
                'h' => "height",
                _ => "é",
            };
            let span = Span::point(120 + i as u32, 1);
            Attr {
                name: name.into(),
                value: Expr::Ident(format!("v{i}"), span),
                span,
                written: ch.is_uppercase(),
            }
        })
        .collect();
    let (a, b) = all.split_at(split);
    let style = |name: &str| match name {
        "A" => Some(a),
        "B" => Some(b),
        _ => unreachable!(),
    };
    let cx = Lowerer(&());
    let mut choices = std::collections::BTreeMap::new();
    let (_, items) = rows_mapped(
        &attrs,
        &style,
        &[],
        grouped.then_some((&cx, "scroll")),
        Some(&mut choices),
    )
    .unwrap()
    .unwrap();
    let mut expected = vec![];
    let source = |value: &Expr| match value {
        Expr::None(_) => 255,
        Expr::Ident(_, span) => (span.line - 120) as u8,
        _ => unreachable!(),
    };
    for row in items {
        let Expr::Ternary(_, left, right, _) = row.value else {
            unreachable!()
        };
        let selection::Choice(first, second) = choices.remove(&row.name).unwrap();
        expected.extend([
            (row.span.line - 120) as u8,
            source(&left),
            source(&right),
            first,
            second,
        ]);
    }
    assert!(choices.is_empty());
    let keys = wire::names(&attrs);
    let mut input = vec![grouped as u8, keys.len() as u8];
    input.extend(keys);
    input.extend(pair_wire::encode(a, b));
    emit("class_pairs", "", &input, split as u64, &expected);
}

pub fn pairs() {
    for pattern in [
        "", "w", "W", "wWwW", "WwWw", "ccCwCW", "WWhChc", "xCXwXchC", "WHcxwhCX", "CxWCcHwH",
    ] {
        for split in 0..=pattern.len() {
            for grouped in [true, false] {
                for own in [
                    &[][..],
                    &["width"],
                    &["color", "é"],
                    &["width", "height", "color", "é"],
                ] {
                    pair_sample(pattern, split, grouped, own);
                }
            }
        }
    }
}
