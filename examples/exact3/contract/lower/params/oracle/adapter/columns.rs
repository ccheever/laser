fn column_pairs(kind: forma::Kind, values: &[String]) -> Vec<(&'static str, String)> {
    let mut pairs = Vec::new();
    for v in values {
        let columns = by_column(kind, v);
        pairs.push((if columns.is_some() { "+" } else { "" }, v.clone()));
        pairs.extend(columns.into_iter().flatten());
    }
    pairs
}

fn request(value: &str, mode: u32) -> Option<String> {
    let mut dst = vec![0; value.len() + 6];
    let n = cl_ffi::cl_scale_request(value.as_bytes(), mode, &mut dst).unwrap();
    (n != 0).then(|| cl_ffi::string(dst, n))
}
fn evaluate_all(value: &str, mode: u32) -> Option<Vec<(&'static str, f32)>> {
    let expr = request(value, mode)?;
    scale::COLUMNS
        .iter()
        .map(|(n, c)| Some((*n, scale::evaluate(&expr, *c)?)))
        .collect()
}
fn first_failed(status: &[u8]) -> Option<usize> {
    cl_ffi::cl_scale_failed(status)
        .unwrap()
        .checked_sub(1)
        .map(|i| i as usize)
}
