pub fn validate_first_party_url(url: &str, allow_dev_loopback: bool) -> Result<(), &'static str> {
    match ss_bindings::ffi::ss_validate_first_party_url(url.as_bytes(), allow_dev_loopback).unwrap()
    {
        0 => Ok(()),
        1 => Err("invalid URL characters"),
        2 => Err("FirstParty X3RS requires https:// or wss:// in production"),
        3 => Err("invalid or missing host"),
        _ => unreachable!(),
    }
}
