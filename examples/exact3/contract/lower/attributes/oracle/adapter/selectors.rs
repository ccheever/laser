pub(crate) fn is_stack_list(list: &Expr, slot: &str) -> bool {
    let (kind, field, args): (u32, &str, &[Expr]) = match list {
        Expr::Call(name, args, _) => (1, name, args),
        Expr::Member(_, field, _) => (2, field, &[]),
        _ => (0, "", &[]),
    };
    let ident = match args.first() {
        Some(Expr::Ident(s, _)) => Some(s.as_str()),
        _ => None,
    };
    cl_ffi::cl_is_stack_list(
        kind,
        field.as_bytes(),
        slot.as_bytes(),
        ident.unwrap_or("").as_bytes(),
        args.len().try_into().unwrap(),
        ident.is_some(),
    )
    .unwrap()
}
pub(crate) fn route_arm_match(cond: &Expr) -> Option<String> {
    fn part(e: &Expr) -> (u32, &str) {
        match e {
            Expr::Member(_, s, _) => (1, s),
            Expr::Str(s, _) => (2, s),
            _ => (0, ""),
        }
    }
    let (eq, (l, a), (r, b)) = match cond {
        Expr::Binary(op, l, r, _) => (matches!(op, contract_syntax::BinOp::Eq), part(l), part(r)),
        _ => (false, (0, ""), (0, "")),
    };
    match cl_ffi::cl_route_arm_match(eq, l, r, a.as_bytes(), b.as_bytes()).unwrap() {
        0 => None,
        1 => Some(a.into()),
        2 => Some(b.into()),
        _ => unreachable!(),
    }
}
