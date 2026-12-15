fn handler_text(op: u32, method: &str, url: &str) -> String {
    let mut out = vec![0; method.len() + url.len() + 40];
    let n = crate::k::term_handlers_text(op, method.as_bytes(), url.as_bytes(), &mut out).unwrap();
    out.truncate(n as usize);
    String::from_utf8(out).unwrap()
}
