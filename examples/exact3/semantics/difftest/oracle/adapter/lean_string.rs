pub(crate) fn string(s: &str) -> String {
    let mut dst = vec![0; s.len() + 2];
    loop {
        let n = crate::dt_ffi::cli_string(s.as_bytes(), &mut dst).unwrap();
        if n == -1 {
            dst.resize(dst.len() * 2, 0);
            continue;
        }
        dst.truncate(usize::try_from(n).unwrap());
        return String::from_utf8(dst).unwrap();
    }
}
