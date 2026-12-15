// ABI projection of public route rows and identity query names.
fn table_bytes(r: &routes::Routes) -> Vec<u8> {
    let n = |i: usize| Value::Number(i as f64);
    let text = |ss: &[String]| Value::list(ss.iter().map(|s| Value::str(s)).collect());
    let rows = r
        .table
        .routes
        .iter()
        .map(|row| {
            Value::record(vec![
                Value::str(&row.name),
                Value::str(&row.pattern),
                n(row.parent.map_or(0, |p| p + 1)),
                n(row.tab as usize),
                n(row.notfound as usize),
                row.allowed_values
                    .as_ref()
                    .map_or_else(|| n(0), |ss| text(ss)),
            ])
        })
        .collect();
    seq(&[Value::list(rows), text(r.identity_queries()), n(0)])
}
