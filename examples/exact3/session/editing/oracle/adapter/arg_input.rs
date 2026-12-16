fn edit_tags(value: &Expr) -> [u32; 2] {
    fn tag(expr: &Expr) -> u32 {
        match expr {
            Expr::Str(..) => 4,
            Expr::Number(..) => 1,
            Expr::Unary(contract_syntax::UnOp::Neg, ..) => 2,
            Expr::Unary(contract_syntax::UnOp::Not, ..) => 3,
            _ => 0,
        }
    }
    let child = match value {
        Expr::Unary(_, value, _) => tag(value),
        _ => 0,
    };
    [tag(value), child]
}

fn edit_attrs(file: &File) -> (Vec<&Attr>, Vec<u32>, Vec<u8>) {
    let mut attrs = Vec::new();
    let mut rows = Vec::new();
    let mut names = Vec::new();
    for node in nodes(file) {
        if let Node::Element {
            attrs: fields,
            span,
            ..
        } = node
        {
            for attr in fields {
                attrs.push(attr);
                rows.extend([
                    span.line,
                    span.col,
                    u32::from(attr.written),
                    u32::try_from(names.len()).unwrap(),
                    attr.name.len().try_into().unwrap(),
                ]);
                rows.extend(edit_tags(&attr.value));
                names.extend(attr.name.as_bytes());
            }
        }
    }
    (attrs, rows, names)
}
fn edit_props(args: &[Attr]) -> (Vec<u32>, Vec<u8>) {
    let mut rows = Vec::new();
    let mut names = Vec::new();
    for arg in args {
        rows.extend([
            u32::try_from(names.len()).unwrap(),
            arg.name.len().try_into().unwrap(),
        ]);
        rows.extend(edit_tags(&arg.value));
        names.extend(arg.name.as_bytes());
    }
    (rows, names)
}
fn edit_origin(
    map: &contract::SourceMap,
    index: usize,
    rows: &[exact_kernel_style::StyleId],
) -> (Vec<u32>, Vec<u8>) {
    let mut origins = Vec::new();
    let mut names = Vec::new();
    for row in rows {
        if let Some(at) = map.written_style(index, *row) {
            origins.extend([
                at.span.line,
                at.span.col,
                names.len().try_into().unwrap(),
                at.name.len().try_into().unwrap(),
            ]);
            names.extend(at.name.as_bytes());
        } else {
            origins.extend([0, 0, u32::MAX, 0]);
        }
    }
    (origins, names)
}
