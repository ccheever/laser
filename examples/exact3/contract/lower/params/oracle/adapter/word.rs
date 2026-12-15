fn found(
    text: &str,
    glued: (bool, bool),
    quote: Option<char>,
) -> (Vec<(usize, usize, String)>, Option<char>) {
    let mut local = [0; 17];
    let mut large;
    let hits: &mut [u32] = if text.len() <= 48 {
        &mut local
    } else {
        large = vec![0; 1 + text.len() * 2];
        &mut large
    };
    let n = cl_ffi::cl_params_found(text.as_bytes(), cl_ffi::flags(glued, quote), hits).unwrap();
    let values = hits[1..1 + 2 * n as usize]
        .chunks_exact(2)
        .map(|p| {
            let (a, b) = (p[0] as usize, p[1] as usize);
            (a, b, text[a + super::PREFIX.len()..b].to_string())
        })
        .collect();
    (values, cl_ffi::quote(hits[0]))
}
fn written(
    text: &str,
    at: At,
    named: &dyn Fn(&str) -> Option<String>,
    bad: &mut Vec<String>,
) -> String {
    let flags = cl_ffi::flags(at.glued, at.quote);
    let found = found(text, at.glued, at.quote).0;
    if found.is_empty() {
        return text.to_string();
    }
    let names: Vec<_> = found
        .iter()
        .filter_map(|(_, _, n)| Some((n, named(n)?)))
        .collect();
    let table = cl_ffi::pairs(names.iter().map(|(k, v)| (k.as_str(), v.as_str())));
    let mut dst = vec![0; text.len() + table.len()];
    let mut hits = vec![0; 1 + found.len() * 2];
    let code =
        cl_ffi::cl_params_rewrite(text.as_bytes(), &table, flags, &mut dst, &mut hits).unwrap();
    bad.extend(
        hits[1..1 + 2 * (code >> 32) as usize]
            .chunks_exact(2)
            .map(|p| text[p[0] as usize..p[1] as usize].to_string()),
    );
    cl_ffi::string(dst, code as u32)
}

fn param_words(text: &str) -> impl Iterator<Item = &str> {
    // Every admitted word is at least six bytes.
    let mut ranges = vec![0; 2 * (text.len() / 6)];
    let n = cl_ffi::cl_params_words(text.as_bytes(), &mut ranges).unwrap() as usize;
    assert!(n <= ranges.len() / 2);
    (0..n).map(move |i| &text[ranges[2 * i] as usize..ranges[2 * i + 1] as usize])
}
