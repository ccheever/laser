fn context_rows<'a>(
    view: &'a [Node],
    styles: &BTreeMap<&str, &[Attr]>,
) -> (String, Vec<u32>, Vec<u32>, Vec<(&'a str, Span)>) {
    let mut pool = String::new();
    let mut rows = Vec::new();
    let mut fields = Vec::new();
    let mut sites = Vec::new();
    let mut stack: Vec<_> = view.iter().rev().map(|n| (n, 0)).collect();
    while let Some((node, depth)) = stack.pop() {
        let mut tag = "";
        let op = match node {
            Node::Element {
                tag: name, attrs, ..
            } => {
                tag = name;
                let class = attrs
                    .iter()
                    .find(|a| a.name == "class")
                    .and_then(|a| match &a.value {
                        Expr::Ident(n, _) => styles.get(n.as_str()).copied(),
                        _ => None,
                    });
                for (base, items) in [(8, class.unwrap_or_default()), (0, attrs.as_slice())] {
                    for a in items {
                        let (kind, value) = match &a.value {
                            Expr::Str(s, _) => (1, s.as_str()),
                            Expr::Bool(b, _) => (2 + u32::from(*b), ""),
                            _ => (0, ""),
                        };
                        fields.extend([pool.len() as u32, a.name.len() as u32, base + kind]);
                        pool.push_str(&a.name);
                        fields.extend([pool.len() as u32, value.len() as u32]);
                        pool.push_str(value);
                    }
                }
                1
            }
            Node::Use { name, span, .. } => {
                sites.push((name.as_str(), *span));
                2
            }
            Node::WithStyle { .. } => 3,
            _ => 0,
        };
        rows.extend([
            depth,
            op,
            pool.len() as u32,
            tag.len() as u32,
            fields.len() as u32 / 5,
        ]);
        pool.push_str(tag);
        for children in node.child_lists().into_iter().rev() {
            stack.extend(children.iter().rev().map(|n| (n, depth + 1)));
        }
    }
    (pool, rows, fields, sites)
}
