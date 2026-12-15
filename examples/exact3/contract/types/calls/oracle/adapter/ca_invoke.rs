fn call_error<T>(p: &[u32], a: &str, b: &str, c: &str, d: &str, at: Span) -> Result<T, TypeError> {
    let (id, message) = text(k::ct_calls_error, p, a, b, c, d);
    err(
        ["", "type-arity", "type-argument"][id as usize],
        message,
        at,
    )
}
#[inline(never)]
pub(super) fn infer_call(
    name: &str,
    args: &[Expr],
    span: Span,
    scope: &Scope,
    shapes: &Shapes,
) -> Result<Ty, TypeError> {
    let mut p = input::invocation(name, args, scope, shapes);
    let mut status = None;
    let op = loop {
        let (code, _) = text(k::ct_calls_invoke, &p, name, "", "", "");
        match code {
            14 => {
                assert_eq!(p[3], u32::MAX);
                status = failure::check(name, args, span, scope, shapes);
                p[3] = status.is_some() as u32
            }
            15 => {
                assert_eq!(p[4], u32::MAX);
                p[4] = routes::value_call(name, args, scope, shapes) as u32
            }
            _ => break code,
        }
    };
    match op {
        1 => {
            for e in args {
                infer(e, scope, shapes)?;
            }
            Ok(Ty::String)
        }
        2 => ids::infer_format_id(args, span, scope, shapes),
        3 => {
            routes::expand_path(args, span, scope, shapes)?;
            Ok(Ty::String)
        }
        4 => strings::check_call(args, span, scope, shapes),
        5 => status.unwrap(),
        6 => records::infer_record(name, args, span, scope, shapes),
        7 => {
            let (params, ret) = &shapes.fns[name];
            for (i, (arg, want)) in args.iter().zip(params).enumerate() {
                let t = infer(arg, scope, shapes)?;
                if !checks::accepts_expr(want, arg, &t, scope, shapes) {
                    let label = contract_syntax::idioms::argument(name, i);
                    let mut hint = shadows::note(name, None, shapes);
                    hint.push_str(&ids::mismatch_hint(want, &t));
                    return call_error(
                        &[1],
                        &label,
                        &want.to_string(),
                        &t.to_string(),
                        &hint,
                        arg.span(),
                    );
                }
            }
            Ok(ret.clone())
        }
        8 => call_error(
            &[0],
            &checks::call_arity(name, args.len(), &shapes.fns[name].0),
            &shadows::note(name, None, shapes),
            "",
            "",
            span,
        ),
        9 => {
            let (r, Ty::Action(params)) = scope.lookup(name).unwrap() else {
                unreachable!()
            };
            component::action_call(name, r, params.as_deref(), args, span, scope, shapes)
        }
        10 => lists::infer_call(Stdlib::from_name(name).unwrap(), args, span, scope, shapes),
        11 | 12 => roster(
            op,
            Stdlib::from_name(name).unwrap(),
            name,
            args,
            span,
            scope,
            shapes,
        ),
        13 => {
            crate::account::other(name, span)?;
            Err(unknown_function(name, scope, shapes, span))
        }
        _ => unreachable!(),
    }
}
fn roster(
    op: u32,
    f: Stdlib,
    name: &str,
    args: &[Expr],
    span: Span,
    scope: &Scope,
    shapes: &Shapes,
) -> Result<Ty, TypeError> {
    routes::not_the_router(f, args, scope, shapes, span)?;
    routes::require_table(f, shapes, span)?;
    geometry::check_call(f, args, scope, span)?;
    if op == 12 {
        let params = f.params().iter().enumerate().map(|(i, spec)| {
            let label = checks::roster_spelling(f, spec);
            text(
                k::ct_calls_return,
                &[0, i as u32, f.min_arity() as u32],
                name,
                label,
                "",
                "",
            )
            .1
        });
        return err(
            "type-arity",
            checks::call_arity(name, args.len(), params),
            span,
        );
    }
    let mut given = Vec::with_capacity(args.len());
    for (i, (arg, spec)) in args.iter().zip(f.params()).enumerate() {
        let (code, body) = text(
            k::ct_calls_spec,
            &input::spec_arg(i, arg),
            name,
            spec,
            input::style(args),
            "",
        );
        let t = match code & 255 {
            0 => {
                let t = infer(arg, scope, shapes)?;
                if !checks::roster_accepts(f, spec, &t) {
                    return call_error(
                        &[2, i as u32, input::tag(&t)],
                        &contract_syntax::idioms::argument(name, i),
                        checks::roster_spelling(f, spec),
                        &t.to_string(),
                        name,
                        arg.span(),
                    );
                }
                t
            }
            1 => {
                literals::literal_argument(name, i, &body, arg)?;
                Ty::String
            }
            2 | 3 => {
                if code & 255 == 3 {
                    literals::currency_code(args, span)?
                }
                literals::digits_argument(name, i, body.split_at((code >> 8) as usize), arg)?;
                Ty::Number
            }
            4 => {
                literals::currency_code(args, span)?;
                Ty::String
            }
            _ => unreachable!(),
        };
        given.push(t)
    }
    routes::location(f, args, scope, shapes)?;
    let (finish, _) = text(
        k::ct_calls_return,
        &[1, given.first().map_or(12, input::tag)],
        name,
        "",
        "",
        "",
    );
    match finish {
        0 => Ok(Ty::from_roster(f.returns())),
        1 => {
            literals::currency_code(args, span)?;
            Ok(Ty::from_roster(f.returns()))
        }
        2 => {
            let (Ty::List(item) | Ty::BoundedList(item, _)) = &given[0] else {
                unreachable!()
            };
            Ok(Ty::Option(item.clone()))
        }
        _ => unreachable!(),
    }
}
