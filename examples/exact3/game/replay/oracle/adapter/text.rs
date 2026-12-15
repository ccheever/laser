#[track_caller]
fn escape(data: &[u8], name: bool) -> String {
    let mut dst = vec![0; 1 + data.len() * if name { 3 } else { 2 }];
    let n = grbindings::ffi::gr_escape(&mut dst, data, name).unwrap();
    assert!(n as usize <= dst.len());
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
#[track_caller]
fn unescape(data: &[u8], name: bool) -> Result<Vec<u8>, Error> {
    let mut dst = vec![0; data.len()];
    let token = grbindings::ffi::gr_unescape(&mut dst, data, name).unwrap();
    let at = token.at as usize;
    match token.code {
        0 => {
            dst.truncate(token.written as usize);
            Ok(dst)
        }
        943 => Err(refusal::half_byte()),
        944 => Err(refusal::name_escape()),
        952 => Err(refusal::text_cause(refusal::int_digit().0)),
        954 => Err(refusal::text_cause(
            refusal::utf8_invalid(token.written as usize, at).0,
        )),
        955 => Err(refusal::text_cause(refusal::utf8_incomplete(at).0)),
        _ => unreachable!(),
    }
}
pub(crate) fn hex(bytes: &[u8]) -> String {
    escape(bytes, false)
}
pub(crate) fn unhex(s: &str) -> Result<Vec<u8>, Error> {
    unescape(s.as_bytes(), false)
}
pub(crate) fn name(s: &str) -> String {
    escape(s.as_bytes(), true)
}
pub(crate) fn unname(s: &str) -> Result<String, Error> {
    // Only construct a Rust String after K accepts the name. An invalid
    // success is a broken K contract and must fail the run.
    Ok(String::from_utf8(unescape(s.as_bytes(), true)?).expect("K returned an invalid name"))
}
