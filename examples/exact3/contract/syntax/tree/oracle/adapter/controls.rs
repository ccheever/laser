fn position(value: &Expr) -> (u32, &[u8]) {
    if let Expr::Ident(word, _) = value {
        (7, word.as_bytes())
    } else {
        (0, &[])
    }
}
fn control_args(attrs: &[Attr]) -> (Vec<u8>, Vec<u32>) {
    let mut data = Vec::new();
    let mut values = Vec::new();
    for attr in attrs {
        data.extend_from_slice(attr.name.as_bytes());
        values.push(data.len().try_into().unwrap());
        if let Expr::Str(s, _) = &attr.value {
            values.push(1);
            data.extend_from_slice(s.as_bytes());
        } else {
            values.push(0);
        }
        values.push(data.len().try_into().unwrap());
    }
    (data, values)
}
