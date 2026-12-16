/// Expr, Scope, Ty and the pointer-keyed map are the caller's Rust
/// objects. K owns the traversal stack and identifies the memo writes.
pub fn infer_recording_ternaries(
    e: &Expr,
    scope: &Scope,
    shapes: &Shapes,
    memo: &mut std::collections::HashMap<*const Expr, Option<Ty>>,
) -> Result<Ty, TypeError> {
    use ct_ffi::ffi::ct_branch_step;
    use std::rc::Rc;
    fn tag(x: &Expr) -> u32 {
        match x {
            Expr::Ternary(..) => 1,
            Expr::Match { .. } => 2,
            Expr::Let { .. } => 3,
            Expr::Typed(..) => 4,
            _ => 0,
        }
    }
    struct Loan<'a> {
        expr: &'a Expr,
        scope: Rc<Scope>,
        first: Option<Ty>,
    }
    let mut loans = vec![Loan {
        expr: e,
        scope: Rc::new(scope.clone()),
        first: None,
    }];
    let mut stack = vec![0; 16];
    let mut reply = tag(e);
    let mut value = None;
    loop {
        let op = ct_branch_step(&mut stack, reply).unwrap();
        if op == u32::MAX {
            stack.resize(stack.len() * 2, 0);
            continue;
        }
        if op == 20 {
            return Ok(value.unwrap());
        }
        if op == 19 {
            loans.pop().unwrap();
            reply = 0;
            continue;
        }
        let current = loans.last_mut().unwrap();
        let expr = current.expr;
        let scope = &current.scope;
        reply = 0;
        match (op, expr) {
            (1, _) => value = Some(infer(expr, scope, shapes)?),
            (2, Expr::Ternary(c, ..)) | (3, Expr::Match { subject: c, .. }) => {
                let ty = infer(c, scope, shapes)?;
                reply = ag::tag(&ty);
                value = Some(ty);
            }
            (4..=10, _) => {
                let mut nested = scope.clone();
                let child = match (op, expr) {
                    (4, Expr::Ternary(_, a, ..)) => a,
                    (5, Expr::Match { var, some, .. }) => {
                        let Ty::Option(inner) = value.take().unwrap() else {
                            unreachable!()
                        };
                        Rc::make_mut(&mut nested).push(vec![(var.clone(), Ref::Local(0), *inner)]);
                        some
                    }
                    (6, Expr::Ternary(_, _, b, _)) | (7, Expr::Match { none: b, .. }) => {
                        current.first = value.take();
                        b
                    }
                    (8, Expr::Let { value, .. }) => value,
                    (9, Expr::Let { name, body, .. }) => {
                        Rc::make_mut(&mut nested).push(vec![(
                            name.clone(),
                            Ref::Local(0),
                            value.take().unwrap(),
                        )]);
                        body
                    }
                    (10, Expr::Typed(inner, ..)) => inner,
                    _ => unreachable!(),
                };
                loans.push(Loan {
                    expr: child,
                    scope: nested,
                    first: None,
                });
                reply = tag(child);
            }
            (11, Expr::Typed(inner, ty, span)) => {
                value = Some(ascribe(
                    value.as_ref().unwrap(),
                    inner,
                    ty,
                    shapes,
                    *span,
                    scope,
                )?);
            }
            (12 | 13, _) => {
                if let Some(t) = current
                    .first
                    .as_ref()
                    .unwrap()
                    .unify(value.as_ref().unwrap())
                {
                    value = Some(t);
                    reply = 1;
                }
            }
            (14, _) => {
                memo.insert(expr as *const Expr, value.clone());
            }
            (15, Expr::Ternary(c, ..)) => {
                memo.insert(expr as *const Expr, None);
                return err(
                    "type-condition",
                    expression_text(36, &value.unwrap().to_string(), ""),
                    c.span(),
                );
            }
            (16, Expr::Match { subject, .. }) => {
                return err(
                    "type-match-subject",
                    expression_text(37, &value.unwrap().to_string(), ""),
                    subject.span(),
                )
            }
            (17 | 18, _) => {
                if op == 17 {
                    memo.insert(expr as *const Expr, None);
                }
                return Err(disagree(
                    expr,
                    current.first.as_ref().unwrap(),
                    value.as_ref().unwrap(),
                ));
            }
            _ => panic!("invalid recording service {op}"),
        }
    }
}
