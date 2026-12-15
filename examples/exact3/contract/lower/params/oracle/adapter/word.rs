fn found(
    text: &str,
    glued: (bool, bool),
    quote: Option<char>,
) -> (Vec<(usize, usize, String)>, Option<char>) {
    let mut hits = vec![0; 1 + text.len() * 2];
    let n =
        cl_ffi::cl_params_found(text.as_bytes(), cl_ffi::flags(glued, quote), &mut hits).unwrap();
    let values = hits[1..1 + 2 * n as usize]
        .chunks_exact(2)
        .map(|p| {
            let (a, b) = (p[0] as usize, p[1] as usize);
            (a, b, text[a + super::PREFIX.len()..b].to_string())
        })
        .collect();
    (values, cl_ffi::quote(hits[0]))
}
