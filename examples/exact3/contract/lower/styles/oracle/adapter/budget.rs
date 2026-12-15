fn charge(budget: &mut Budget, op: u32, count: usize) -> Option<()> {
    let code = cl_ffi::cl_styles_fold_charge(
        u32::try_from(budget.steps).unwrap(),
        op,
        u64::try_from(count).unwrap(),
    )
    .unwrap();
    crate::tags::record("fold_charge");
    budget.steps = code as u32 as usize;
    match code >> 32 {
        0 => Some(()),
        1 => budget.decline(Limit::Visits),
        3 => budget.decline(Limit::Bytes),
        _ => unreachable!(),
    }
}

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
