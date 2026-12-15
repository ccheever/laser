pub fn validate_first_party_url(url: &str, allow_dev_loopback: bool) -> Result<(), &'static str> {
    let code =
        ss_bindings::ffi::ss_validate_first_party_url(url.as_bytes(), allow_dev_loopback).unwrap();
    if code == 0 {
        return Ok(());
    }
    let mut buf = [0; 128];
    let n = ss_bindings::ffi::ss_url_message(code, &mut buf).unwrap();
    Err(ss_bindings::static_text(&buf[..n as usize]))
}
