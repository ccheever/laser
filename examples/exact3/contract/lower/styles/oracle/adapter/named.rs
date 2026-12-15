fn named_stream(cx: &crate::cx::LowerCx, a: &Attr) -> (Vec<u8>, Vec<Span>) {
    fn push(data: &mut Vec<u8>, text: &str) {
        data.extend(u32::try_from(text.len()).unwrap().to_le_bytes());
        data.extend(text.as_bytes());
    }
    let mut leaves = vec![];
    crate::theme::leaves(&a.value, &mut Vec::new(), &mut leaves);
    let mut data = vec![];
    let mut spans = vec![];
    for leaf in leaves {
        spans.push(leaf.span());
        let text = if let Expr::Str(text, _) = leaf {
            text.as_str()
        } else {
            data.extend([9, 0, 0, 0, 0, 0, 0, 0, 0]);
            continue;
        };
        let (tag, values) = match crate::theme::measure_values(cx, text) {
            Some((forma::Kind::Type, values)) => (7, values),
            Some((forma::Kind::Family, values)) => (8, values),
            _ => (9, vec![]),
        };
        data.push(tag);
        push(&mut data, text);
        data.extend(u32::try_from(values.len()).unwrap().to_le_bytes());
        for v in values {
            push(&mut data, &v);
        }
    }
    (data, spans)
}
