fn column_pairs(kind: forma::Kind, values: &[String]) -> Vec<(&'static str, String)> {
    let mut pairs = Vec::new();
    for v in values {
        let columns = by_column(kind, v);
        pairs.push((if columns.is_some() { "+" } else { "" }, v.clone()));
        pairs.extend(columns.into_iter().flatten());
    }
    pairs
}
