fn escape(data: &[u8], name: bool) -> String {
    let mut dst = vec![0; 1 + data.len() * if name { 3 } else { 2 }];
    let n = grbindings::ffi::gr_escape(&mut dst, data, name).unwrap();
    assert!(n as usize <= dst.len());
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
fn unescape(data: &[u8], name: bool) -> Result<Vec<u8>, Error> {
    let mut dst = vec![0; data.len()];
    let token = grbindings::ffi::gr_unescape(&mut dst, data, name).unwrap();
    let i = token.at as usize;
    dst.truncate(token.written as usize);
    match token.code {
        0 => Ok(dst),
        943 => Err(refusal::half_byte()),
        944 => Err(refusal::name_escape()),
        952 => {
            let part = if i == data.len() {
                &dst[..]
            } else {
                &data[i..i + 2]
            };
            match std::str::from_utf8(part) {
                Err(e) => Err(utf8(e)),
                Ok(_) => Err(refusal::text_cause(refusal::int_digit().0)),
            }
        }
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
    String::from_utf8(unescape(s.as_bytes(), true)?).map_err(|e| utf8(e.utf8_error()))
}
