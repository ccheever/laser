fn read(css: &str) -> (Vec<Token>, Vec<(String, String)>) {
    let bytes = crate::fe::call(crate::fe::sheet, css.as_bytes());
    let mut tokens = Vec::new();
    let mut refused = Vec::new();
    for (tag, name, value) in crate::fe::pairs(&bytes) {
        if tag == 4 {
            refused.push((name, value));
        } else {
            tokens.push(Token {
                name,
                value,
                fixed: tag & 2 != 0,
                note: (tag & 1 != 0).then_some("its fallback dropped: a token is never undefined"),
            });
        }
    }
    (tokens, refused)
}
