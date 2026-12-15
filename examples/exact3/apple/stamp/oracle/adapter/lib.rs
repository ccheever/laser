fn refusal(code: u32, s: &[u8], extra: &[u8]) -> String {
    let mut d = vec![0; s.len() + extra.len() + 128];
    let n = ast::ast_refusal(code, s, extra, &mut d).unwrap() as usize;
    if n > d.len() {
        d.resize(n, 0);
        assert_eq!(
            ast::ast_refusal(code, s, extra, &mut d).unwrap() as usize,
            n
        );
    }
    d.truncate(n);
    String::from_utf8(d).unwrap()
}
