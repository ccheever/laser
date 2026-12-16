pub(crate) fn values(cx: &LowerCx, text: &str) -> Option<Vec<String>> {
    let mut scratch = [0; 64];
    if cl_ffi::cl_scale_values(text.as_bytes(), &[], &mut scratch).unwrap() == 0 {
        return None;
    }
    let data = cl_ffi::pairs(cx.scale_declared.iter().map(|s| (s.as_str(), "")));
    let mut dst = vec![0; 64];
    let n = cl_ffi::cl_scale_declared(&data, text.as_bytes(), &mut vec![0; data.len()], &mut dst)
        .unwrap();
    (n != 0).then(|| {
        cl_ffi::string(dst, n)
            .split('|')
            .map(str::to_string)
            .collect()
    })
}
pub(crate) fn sizes() -> impl Iterator<Item = (String, String)> {
    (0..).map_while(|index| {
        let mut dst = vec![0; 64];
        let n = cl_ffi::cl_scale_sizes(index, &mut dst).unwrap();
        (n != 0).then(|| {
            let entry = cl_ffi::string(dst, n);
            let (k, v) = entry.split_once('=').unwrap();
            (k.to_string(), v.to_string())
        })
    })
}
pub(crate) fn px(n: f32) -> String {
    let mut dst = vec![0; 64];
    let size = cl_ffi::cl_scale_px(n.to_bits(), &mut dst).unwrap();
    cl_ffi::string(dst, size)
}

pub(crate) fn expanded(kind: forma::Kind, values: &[String]) -> Vec<String> {
    let (data, rows, n) = tuple_query(kind, 0, "", values.iter().map(String::as_str));
    rows[..2 * n]
        .chunks_exact(2)
        .map(|r| String::from_utf8(data[r[0] as usize..r[1] as usize].to_vec()).unwrap())
        .collect()
}
pub(crate) fn place(kind: forma::Kind, values: &[String], px_text: &str) -> Option<String> {
    let (dst, _, n) = tuple_query(kind, 1, px_text, values.iter().map(String::as_str));
    (n != 0).then(|| String::from_utf8(dst[..n].to_vec()).unwrap())
}
pub(crate) fn columns(value: &str) -> Option<Vec<(&'static str, f32)>> {
    evaluate_all(value, 0)
}
pub(crate) fn ranged(value: &str) -> Option<Vec<(&'static str, f32)>> {
    evaluate_all(value, 1)
}
pub(crate) fn unfolded(value: &str) -> Option<&'static str> {
    let expr = request(value, 0)?;
    let results = column_names()
        .enumerate()
        .map(|(i, _)| evaluate(&expr, i).is_none() as u8)
        .collect::<Vec<_>>();
    column_names().nth(first_failed(&results)?)
}
pub(crate) fn shadow_columns(value: &str) -> Option<Vec<(&'static str, Option<String>)>> {
    let expr = request(value, 2)?;
    Some(
        column_names()
            .enumerate()
            .map(|(i, name)| (name, shadow(&expr, i)))
            .collect(),
    )
}
pub(crate) fn refusal(kind: forma::Kind, name: &str, v: &str) -> Option<(&'static str, String)> {
    let (dst, _, n) = tuple_query(kind, 2, name, std::iter::once(v));
    (n != 0).then(|| {
        (
            if kind == forma::Kind::Length {
                "forma-kind"
            } else {
                "forma-base-expression"
            },
            String::from_utf8(dst[..n].to_vec()).unwrap(),
        )
    })
}
