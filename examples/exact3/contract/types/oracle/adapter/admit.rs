use ct_ffi::ffi;

fn pack(schemes: &[&str]) -> (Vec<u8>, Vec<u32>) {
    let mut bytes = Vec::with_capacity(schemes.iter().map(|s| s.len()).sum());
    let mut ends = Vec::with_capacity(schemes.len());
    for s in schemes {
        bytes.extend_from_slice(s.as_bytes());
        ends.push(u32::try_from(bytes.len()).unwrap());
    }
    (bytes, ends)
}

/// Check a borrowed URL against the K policy.
pub fn admit_url_scheme(raw: &str, sink: UrlSink, schemes: &[&str]) -> Result<(), UrlRefusal> {
    let (custom, ends) = pack(schemes);
    let mut dst = vec![0; raw.len()];
    let word = ffi::ct_admit_url_scheme(raw.as_bytes(), sink as u32, &custom, &ends, &mut dst)
        .expect("Laser admission");
    dst.truncate(word as u32 as usize);
    match word >> 32 {
        0 => Ok(()),
        1 => Err(UrlRefusal::ForbiddenScheme(match dst.as_slice() {
            b"javascript" => "javascript",
            b"vbscript" => "vbscript",
            _ => unreachable!("unknown static refusal"),
        })),
        2 => Err(UrlRefusal::DisallowedDataUrl),
        3 => Err(UrlRefusal::SchemeRelative),
        4 => Err(UrlRefusal::UndeclaredScheme(
            String::from_utf8(dst).unwrap(),
        )),
        5 => Err(UrlRefusal::ControlCharacter),
        _ => unreachable!("invalid adapter capacity or UTF-8"),
    }
}
