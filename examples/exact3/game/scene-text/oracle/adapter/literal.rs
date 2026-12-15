fn default_literal(s: &[u8], color: bool) -> String {
    let mut buf = vec![0; 6 * s.len() + 2];
    let n = st_k::st_default(s, color, &mut buf).unwrap();
    buf.truncate(usize::try_from(n).unwrap());
    String::from_utf8(buf).unwrap()
}
