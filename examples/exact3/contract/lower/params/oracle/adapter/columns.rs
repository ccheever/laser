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
// Each range is an opaque request for one kernel fold. The source,
// range table and reply bits stay together until the K writer returns.
fn plan(value: &str, column: usize, shadow: bool) -> (Vec<u32>, Vec<u8>) {
    // Every shadow request contains a base spelling of at least eight bytes.
    let bound = if shadow { value.len() / 8 } else { 1 };
    let mut rows = vec![0; 4 * bound];
    let mut dst = vec![0; value.len() + 6 * bound];
    let n = cl_ffi::cl_scale_plan(
        value.as_bytes(),
        column.try_into().unwrap(),
        shadow,
        &mut rows,
        &mut dst,
    )
    .unwrap() as usize;
    assert!(n <= bound);
    rows.truncate(4 * n);
    (rows, dst)
}
fn evaluate(value: &str, column: usize) -> Option<f32> {
    let (rows, dst) = plan(value, column, false);
    assert_eq!(rows.len(), 4);
    scale::fold(std::str::from_utf8(&dst[rows[2] as usize..rows[3] as usize]).unwrap())
}
fn shadow(value: &str, column: usize) -> Option<String> {
    let (rows, dst) = plan(value, column, true);
    let mut replies = Vec::with_capacity(rows.len() / 4);
    for row in rows.chunks_exact(4) {
        let expr = std::str::from_utf8(&dst[row[2] as usize..row[3] as usize]).unwrap();
        replies.push(scale::fold(expr)?.to_bits());
    }
    let mut out = vec![0; value.len() + 64 * replies.len()];
    let n = cl_ffi::cl_scale_finish(value.as_bytes(), &rows, &replies, &mut out).unwrap();
    Some(cl_ffi::string(out, n))
}
fn evaluate_all(value: &str, mode: u32) -> Option<Vec<(&'static str, f32)>> {
    let expr = request(value, mode)?;
    scale::COLUMNS
        .iter()
        .enumerate()
        .map(|(i, (n, _))| Some((*n, evaluate(&expr, i)?)))
        .collect()
}
fn first_failed(status: &[u8]) -> Option<usize> {
    cl_ffi::cl_scale_failed(status)
        .unwrap()
        .checked_sub(1)
        .map(|i| i as usize)
}
