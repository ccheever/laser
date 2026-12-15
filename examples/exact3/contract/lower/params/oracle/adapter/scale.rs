pub(crate) fn values(cx: &LowerCx, text: &str) -> Option<Vec<String>> {
    let mut scratch = [0; 64];
    if cl_ffi::cl_scale_values(text.as_bytes(), &[], &mut scratch).unwrap() == 0 {
        return None;
    }
    let data = cl_ffi::pairs(cx.scale_declared.iter().map(|s| (s.as_str(), "")));
    let mut dst = vec![0; 64];
    let n = cl_ffi::cl_scale_values(text.as_bytes(), &data, &mut dst).unwrap();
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
    let pairs = column_pairs(kind, values);
    let table = cl_ffi::pairs(pairs.iter().map(|(k, v)| (*k, v.as_str())));
    let mut rows = vec![0; pairs.len() * 2];
    let n = cl_ffi::cl_scale_expanded(&table, &mut rows).unwrap();
    rows[..2 * n as usize]
        .chunks_exact(2)
        .map(|r| String::from_utf8(table[r[0] as usize..r[1] as usize].to_vec()).unwrap())
        .collect()
}

pub(crate) fn place(kind: forma::Kind, values: &[String], px_text: &str) -> Option<String> {
    let pairs = column_pairs(kind, values);
    let table = cl_ffi::pairs(pairs.iter().map(|(k, v)| (*k, v.as_str())));
    let mut dst = vec![0; table.len() + 16];
    let n = cl_ffi::cl_scale_place(&table, px_text.as_bytes(), &mut dst).unwrap();
    (n != 0).then(|| cl_ffi::string(dst, n))
}
