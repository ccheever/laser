fn text(mut dst: Vec<u8>, word: u64) -> String {
    assert_eq!(word >> 32, 0);
    dst.truncate(word as usize);
    String::from_utf8(dst).unwrap()
}

fn output(bytes: &[u8]) -> Vec<u8> {
    // Every scheme byte can require an escape and each entry two quotes
    // and a separator. The fixed part of each template fits in 512 bytes.
    vec![0; 512 + 5 * bytes.len()]
}

/// Admitted schemes in K publication order.
pub fn allowed_schemes(sink: UrlSink, schemes: &[&str]) -> Vec<String> {
    let (custom, ends) = pack(schemes);
    let mut dst = output(&custom);
    let word = ffi::ct_allowed_schemes(sink as u32, &custom, &ends, &mut dst).unwrap();
    text(dst, word).split(',').map(String::from).collect()
}

/// Regular expression for the declared schemes.
pub fn allowed_schemes_pattern(sink: UrlSink, schemes: &[&str]) -> String {
    let (custom, ends) = pack(schemes);
    let mut dst = output(&custom);
    let word = ffi::ct_allowed_schemes_pattern(sink as u32, &custom, &ends, &mut dst).unwrap();
    text(dst, word)
}

/// Browser helper emitted by K.
pub fn runtime_safe_href_js(schemes: &[&str]) -> String {
    let (custom, ends) = pack(schemes);
    let mut dst = output(&custom);
    let word = ffi::ct_runtime_safe_href_js(&custom, &ends, &mut dst).unwrap();
    text(dst, word)
}

/// Normalized origin or the checker's diagnostic.
pub fn normalize_http_origin(url: &str) -> Result<String, String> {
    let mut dst = vec![0; url.len() + 160];
    let word = ffi::ct_normalize_http_origin(url.as_bytes(), &mut dst).unwrap();
    let s = text(dst, word & 0xffff_ffff);
    match word >> 32 {
        0 => Ok(s),
        1 => Err(s),
        _ => unreachable!("invalid adapter capacity or UTF-8"),
    }
}
