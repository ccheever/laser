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

fn tuple_query<'a>(
    kind: forma::Kind,
    mode: u32,
    key: &str,
    values: impl Iterator<Item = &'a str>,
) -> (Vec<u8>, Vec<u32>, usize) {
    let tag = match kind {
        forma::Kind::Length => 1,
        forma::Kind::BoxShadow => 2,
        forma::Kind::TextShadow => 3,
        _ => 0,
    };
    let mut text = Vec::new();
    let mut max = 0;
    let mut capacity = 0;
    let mut ends = vec![];
    for v in values {
        let n = v.len();
        max = max.max(n);
        capacity += 9 + n + 5 * (24 + n + 64 * (1 + n / 8));
        text.extend_from_slice(v.as_bytes());
        ends.push(u32::try_from(text.len()).unwrap());
    }
    let folds = 1 + max / 8;
    let css = max + 64 * folds;
    let mut data = vec![0; capacity];
    let mut dst = vec![
        0;
        if mode == 0 {
            0
        } else {
            512 + capacity + key.len()
        }
    ];
    let mut rows = vec![0; 12 * ends.len()];
    let n = cl_ffi::cl_scale_tuples(
        tag,
        mode,
        key.as_bytes(),
        &text,
        &ends,
        &mut data,
        &mut vec![0; max + 6],
        &mut vec![0; 4 * folds],
        &mut vec![0; folds],
        &mut vec![0; max + 6 * folds],
        &mut vec![0; css + 32],
        &mut vec![0; css],
        &mut rows,
        &mut dst,
    )
    .unwrap();
    assert_ne!(n, u32::MAX, "scale mode {mode} tag {tag} {text:?}");
    (if mode == 0 { data } else { dst }, rows, n as usize)
}
