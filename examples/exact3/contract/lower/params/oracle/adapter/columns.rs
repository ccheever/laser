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
fn column_names() -> impl Iterator<Item = &'static str> {
    (0..).map_while(|i| {
        let mut dst = [0; 16];
        let n = cl_ffi::cl_scale_column(i, &mut dst).unwrap() as usize;
        let name = std::str::from_utf8(&dst[..n]).unwrap();
        if n == 0 {
            return None;
        }
        // Convert the borrowed K spelling to the static string in the Rust ABI.
        let result = scale::COLUMNS.iter().find(|(key, _)| *key == name);
        assert!(result.is_some(), "unknown kernel column {name}");
        Some(result.unwrap().0)
    })
}
fn fold_request(expr: &[u8], column: usize) -> Option<f32> {
    let answer = cl_ffi::cl_scale_evaluate(
        expr,
        column.try_into().unwrap(),
        &mut vec![0; expr.len() + 32],
    )
    .unwrap();
    (answer != 0).then(|| f32::from_bits(answer as u32))
}
fn shadow_error(tag: u32, text: &str) -> Option<String> {
    let mut dst = vec![0; 128];
    let n =
        cl_ffi::cl_scale_shadow_reason(tag, text.as_bytes(), &mut vec![0; text.len()], &mut dst)
            .unwrap();
    assert!(n as usize <= dst.len());
    (n != 0).then(|| cl_ffi::string(dst, n))
}
fn evaluate(value: &str, column: usize) -> Option<f32> {
    let (rows, dst) = plan(value, column, false);
    assert_eq!(rows.len(), 4);
    fold_request(&dst[rows[2] as usize..rows[3] as usize], column)
}
fn shadow(value: &str, column: usize) -> Option<String> {
    let (rows, dst) = plan(value, column, true);
    let mut replies = Vec::with_capacity(rows.len() / 4);
    for row in rows.chunks_exact(4) {
        let expr = std::str::from_utf8(&dst[row[2] as usize..row[3] as usize]).unwrap();
        replies.push(fold_request(expr.as_bytes(), column)?.to_bits());
    }
    let mut out = vec![0; value.len() + 64 * replies.len()];
    let n = cl_ffi::cl_scale_finish(value.as_bytes(), &rows, &replies, &mut out).unwrap();
    Some(cl_ffi::string(out, n))
}
fn evaluate_all(value: &str, mode: u32) -> Option<Vec<(&'static str, f32)>> {
    let expr = request(value, mode)?;
    column_names()
        .enumerate()
        .map(|(i, n)| Some((n, evaluate(&expr, i)?)))
        .collect()
}
fn first_failed(status: &[u8]) -> Option<usize> {
    cl_ffi::cl_scale_failed(status)
        .unwrap()
        .checked_sub(1)
        .map(|i| i as usize)
}
