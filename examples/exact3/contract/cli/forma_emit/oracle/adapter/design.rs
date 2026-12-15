fn packet(folding: &exact_forma::Folding, source: &str) -> Vec<u8> {
    let tokens = tokens(folding);
    let mut fields = vec![source];
    for axis in &folding.design.axes {
        fields.push(&axis.name.value);
        fields.extend(axis.values.iter().map(String::as_str));
        fields.push("");
    }
    let first = fields.len();
    for token in &tokens {
        fields.push(&token.name);
        fields.push(&token.kind);
        fields.extend(token.css.iter().map(String::as_str));
    }
    crate::fe::packet(folding.tuples, first, &fields)
}
