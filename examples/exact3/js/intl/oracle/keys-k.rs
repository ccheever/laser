fn keys(t: &str) -> (String, String) {
    let key = |all| {
        let mut dst = vec![0; t.len()];
        let r = intl_abi::catalogue::intl_locale(t.as_bytes(), all, &mut dst).unwrap();
        dst.truncate(usize::try_from(r >> 32).unwrap());
        String::from_utf8(dst).unwrap()
    };
    (key(true), key(false))
}
