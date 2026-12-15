pub(super) fn called_for_value(stmt: &Stmt, sc: &Scope, sh: &Shapes) -> Option<TypeError> {
    let (x, v) = Tape::statement(stmt, sc, sh);
    let (i, message) = text(k::ct_calls_value, &x.p, "", &x.a, "", "");
    (i != 0).then(|| TypeError {
        id: "type-call-value",
        message,
        span: v[i as usize - 1].span(),
    })
}
fn contains_action(t: &Ty) -> bool {
    let mut p = vec![4];
    input::spine(t, &mut p);
    text(k::ct_calls_value, &p, "", "", "", "").0 != 0
}
fn action_arg(name: &str, args: &[Expr], sc: &Scope, sh: &Shapes) -> Result<(), TypeError> {
    let v = args.iter().collect::<Vec<_>>();
    let mut x = Tape::values(0, "", &v, sc, sh);
    loop {
        let (code, msg) = text(k::ct_calls_value, &x.p, name, &x.a, "", "");
        if code == 0 {
            return Ok(());
        }
        if code >> 31 == 0 {
            return err("type-call-action-arg", msg, args[code as usize - 1].span());
        }
        let i = (code & 0x7fffffff) as usize;
        x.inferred(i, &infer(&args[i], sc, sh).unwrap_or(Ty::Unknown));
    }
}
pub(super) fn argument_type(
    name: &str,
    e: &Expr,
    want: &Ty,
    sc: &Scope,
    sh: &Shapes,
    binding: bool,
) -> Result<(), TypeError> {
    let t = infer(e, sc, sh)?;
    if checks::accepts_expr(want, e, &t, sc, sh) {
        return Ok(());
    }
    let mut suffix = crate::enums::rejection(want, e);
    let end = suffix.len() as u32;
    suffix.push_str(&shadows::note(name, Some(sc.component()), sh));
    call_error(
        &[3, end, binding as u32],
        shown(name),
        &want.to_string(),
        &t.to_string(),
        &suffix,
        e.span(),
    )
}
fn bind(
    mut p: [u32; 13],
    name: &str,
    args: &[Expr],
    params: &[Ty],
    component: &[Ty],
    bindings: Option<&Bindings<'_>>,
    scope: &Scope,
    sh: &Shapes,
    span: Span,
) -> Result<(), TypeError> {
    let short = if p[0] == 0 { name } else { shown(name) };
    loop {
        let (code, body) = ask(k::ct_calls_bind, &p, name.as_bytes(), "", "", &[]);
        if code == 0 {
            return Ok(());
        }
        if code == 1 || code == 2 {
            return err(
                ["", "syntax-call-target", "type-call-arity"][code as usize],
                String::from_utf8(body).unwrap(),
                span,
            );
        }
        assert!(code > p[12]);
        p[12] = code;
        let mut words = body
            .chunks_exact(4)
            .map(|v| u32::from_le_bytes(v.try_into().unwrap()) as usize);
        let (start, from, n) = (
            words.next().unwrap(),
            words.next().unwrap(),
            words.next().unwrap(),
        );
        let given = &args[start..start + n];
        match code {
            3 => action_arg(short, given, scope, sh)?,
            4 => {
                for e in given {
                    infer(e, scope, sh)?;
                }
            }
            5 => {
                for (i, e) in given.iter().enumerate() {
                    argument_type(short, e, &params[from + i], scope, sh, false)?
                }
            }
            6 => {
                for (i, e) in given.iter().enumerate() {
                    let t = &params[from + i];
                    let at = e.span();
                    let mut q = [
                        at.source_id,
                        span.source_id,
                        at.line,
                        span.line,
                        different_scalar_kinds(&component[i], t) as u32,
                        u32::MAX,
                    ];
                    if text(k::ct_calls_recheck, &q, "", "", "", "").0 == 2 {
                        q[5] = infer(e, scope, sh).is_ok() as u32;
                        if text(k::ct_calls_recheck, &q, "", "", "", "").0 == 1 {
                            argument_type(short, e, t, scope, sh, false)?
                        }
                    }
                }
            }
            7 => {
                for (i, e) in given.iter().enumerate() {
                    if let Expr::Ident(n, _) = e {
                        if let Some((e, sc)) = bindings.unwrap().curried.get(n.as_str()) {
                            argument_type(name, e, &params[from + i], sc, sh, true)?
                        }
                    }
                }
            }
            _ => unreachable!(),
        }
    }
}
pub(super) fn prop_args(
    name: &str,
    params: Option<&[Ty]>,
    args: &[Expr],
    sc: &Scope,
    sh: &Shapes,
    span: Span,
) -> Result<(), TypeError> {
    bind(
        input::prop_rows(params, args.len()),
        name,
        args,
        params.unwrap_or_default(),
        &[],
        None,
        sc,
        sh,
        span,
    )
}
pub(super) fn check(
    stmt: &Stmt,
    lifted: bool,
    names: &crate::actions::Names<'_>,
    ct: &ComponentTypes,
    sc: &Scope,
    sh: &Shapes,
    b: &Bindings<'_>,
) -> Result<(), TypeError> {
    let (name, args) = match stmt {
        Stmt::Call { action, args, .. } => (action.as_str(), args.as_slice()),
        _ => ("", &[][..]),
    };
    let ci = names.actions.get(name).copied();
    let params = ci
        .and_then(|i| ct.actions.get(i))
        .map_or(&[][..], Vec::as_slice);
    let inner = ci
        .and_then(|i| b.component_params.get(i))
        .copied()
        .flatten()
        .unwrap_or_default();
    let cap = ci.map_or(0, |i| sc.action_captures(Ref::Action(i as u32)));
    bind(
        input::binding_rows(stmt, lifted, ci, cap, params.len(), inner.len()),
        name,
        args,
        params,
        inner,
        Some(b),
        sc,
        sh,
        stmt.span(),
    )
}
