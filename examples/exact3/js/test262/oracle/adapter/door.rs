pub(crate) fn door(event: u32, name: &str) -> Refusal {
    let mut code = vec![0; 24];
    let mut message = vec![0; (name.len() + 64).min(u32::MAX as usize)];
    let n = crate::ffi::t262_refusal(event, name.as_bytes(), &mut code, &mut message).unwrap();
    assert_ne!(n, u64::MAX);
    code.truncate((n >> 32) as usize);
    message.truncate(n as u32 as usize);
    Refusal {
        code: String::from_utf8(code).unwrap(),
        message: String::from_utf8(message).unwrap(),
    }
}
