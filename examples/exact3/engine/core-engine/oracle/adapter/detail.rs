fn ce_engine_detail(tag: u32, url: &str) -> String {
    let n = ce_bindings::ce_engine_detail(tag, url.as_bytes(), &mut []).unwrap();
    assert_ne!(n, u32::MAX);
    let mut dst = vec![0; n as usize];
    let written = ce_bindings::ce_engine_detail(tag, url.as_bytes(), &mut dst).unwrap();
    assert_eq!(written, n);
    String::from_utf8(dst).unwrap()
}
