pub(super) fn quote(s: &str) -> String {
    let mut dst = vec![0; 6 * s.len() + 2];
    let n = pt::pt_quote(s.as_bytes(), &mut dst).unwrap();
    dst.truncate(usize::try_from(n).unwrap());
    String::from_utf8(dst).unwrap()
}
