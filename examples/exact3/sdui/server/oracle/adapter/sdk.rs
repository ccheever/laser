pub fn validate_first_party_url(url: &str, allow_dev_loopback: bool) -> Result<(), &'static str> {
    let code =
        ss_bindings::ffi::ss_validate_first_party_url(url.as_bytes(), allow_dev_loopback).unwrap();
    if code == 0 {
        return Ok(());
    }
    // Preserve the public static lifetime without duplicating K's text in the host.
    static MESSAGES: [std::sync::OnceLock<String>; 3] = [const { std::sync::OnceLock::new() }; 3];
    Err(MESSAGES[code as usize - 1].get_or_init(|| {
        let mut buf = [0; 128];
        let n = ss_bindings::ffi::ss_url_message(code, &mut buf).unwrap();
        assert!(n > 0);
        std::str::from_utf8(&buf[..n as usize]).unwrap().to_owned()
    }))
}
