fn context_cases(out: &mut std::fs::File) {
    use std::io::Write;
    let styled = contract_syntax::parse(
        "component App\n  view\n    column appearance=\"none\" listStyle=\"none\"\n",
    )
    .unwrap();
    let Node::Element { attrs, .. } = &styled.components[0].view[0] else {
        unreachable!()
    };
    let styles = BTreeMap::from([("flat", attrs.as_slice())]);
    let mut inputs: Vec<_> = BAD_TAGS
        .iter()
        .copied()
        .chain(PLAIN.iter().copied())
        .map(str::to_owned)
        .collect();
    for root in ["view", "button", "list", "scroll"] {
        for attr in [
            "class=flat",
            "class=flat appearance=\"auto\"",
            "class=flat listStyle=\"auto\"",
            "appearance=\"none\"",
            "listStyle=\"none\"",
            "a11y-merge=true",
            "a11y-merge=false",
            "a11y-merge=x",
            "role=\"alertdialog\"",
            "role=\"tabpanel\"",
            "popover=true",
            "popover=false a11y-merge=true",
        ] {
            inputs.push(format!("{root} {attr}"));
        }
    }
    for root in inputs {
        let src=format!("component App\n  view\n    X()\n    {root}\n      X()\n      column\n        X()\n      X()\n    row\n      X()\n");
        let input = contract_syntax::parse(&src).unwrap_or_else(|e| panic!("{src} {e:?}"));
        let view = &input.components[0].view;
        let (text, rows, fields, sites) = context_rows(view, &styles);
        let want = use_contexts(view, &styles, false);
        let keys: Vec<_> = want["X"]
            .iter()
            .map(|(_, ctx)| {
                ctx.map_or(u32::MAX, |k| {
                    u32::from(k.a11y_merged) + 2 * u32::from(k.popover_child)
                })
            })
            .collect();
        assert_eq!(sites.len(), keys.len());
        writeln!(
            out,
            "context\t{text}\t{}\t{}\t{}",
            words(&rows),
            words(&fields),
            words(&keys)
        )
        .unwrap();
    }
}
