fn refusal(a: &Attr, why: Why, literal: &str, span: Span, tokens: &Tokens) -> LowerError {
    let (tag, name) = match why {
        Why::Unnamed => (2, String::new()),
        Why::Computed => (3, String::new()),
        Why::Unknown(n, f) => (4 + f as u32, n),
    };
    let (kinds, role) = if tag >= 4 {
        (
            kinds(a),
            crate::theme::role_named(&format!("-{name}"))
                .map(|(_, r)| r)
                .unwrap_or_default(),
        )
    } else {
        (vec![], String::new())
    };
    let kinds = cl_ffi::pairs(kinds.iter().map(|k| (k.name(), "")));
    let names = cl_ffi::pairs(
        tokens
            .names
            .iter()
            .map(|(n, k)| (n.as_str(), k.map_or("", forma::Kind::name))),
    );
    let mut dst = vec![
        0;
        512 + 2 * a.name.len()
            + literal.len()
            + name.len()
            + 2 * role.len()
            + 3 * names.len()
            + 2 * kinds.len()
    ];
    let n = cl_ffi::cl_var_tokens_refusal(
        a.name.as_bytes(),
        literal.as_bytes(),
        name.as_bytes(),
        role.as_bytes(),
        &kinds,
        &names,
        tag,
        tokens.designed,
        &mut dst,
    )
    .unwrap();
    LowerError {
        id: if tag >= 4 {
            "forma-unknown-token"
        } else {
            "lower-attr-value"
        },
        message: cl_ffi::string(dst, n),
        span,
    }
}
