fn sourced(tag: &str) -> bool {
    cl_ffi::cl_params_source(tag.as_bytes(), b"", true).unwrap()
}
fn source(tag: &str, name: &str) -> bool {
    cl_ffi::cl_params_source(tag.as_bytes(), name.as_bytes(), false).unwrap()
}
fn symbolic(e: &Expr) -> bool {
    let (tag, first) = match e {
        Expr::Str(s, _) => (1, s.as_str()),
        Expr::Template(parts, _) => match parts.first() {
            Some(TemplatePart::Text(s)) => (2, s.as_str()),
            _ => (2, ""),
        },
        _ => (0, ""),
    };
    cl_ffi::cl_params_symbolic(tag, first.as_bytes()).unwrap()
}
fn scoped(span: Span, name: &str, place: String, fix: &str) -> LowerError {
    let mut dst = vec![0; 96 + name.len() + place.len() + fix.len()];
    let n = cl_ffi::cl_params_scoped(name.as_bytes(), place.as_bytes(), fix.as_bytes(), &mut dst)
        .unwrap();
    LowerError {
        id: "forma-param-scope",
        span,
        message: cl_ffi::string(dst, n),
    }
}
