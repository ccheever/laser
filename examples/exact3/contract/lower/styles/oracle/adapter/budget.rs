fn display_limit(limit: Limit, span: contract_syntax::Span) -> String {
    let mut dst = vec![0; 192];
    let kind = match limit {
        Limit::Visits => 1,
        Limit::Depth => 2,
        Limit::Bytes => 3,
    };
    let len = cl_ffi::cl_styles_fold_diagnostic(kind, span.line, span.col, &mut dst).unwrap();
    crate::tags::record("fold_diagnostic");
    crate::lower_style_k::text(dst, len)
}
