fn expression_text(code: u32, a: &str, b: &str) -> String {
    use ct_ffi::ffi as k;
    let mut data = vec![0; 256 + 4 * a.len() + b.len()];
    let text = if code >= 40 {
        k::ct_resolve_text
    } else {
        k::ct_expr_text
    };
    let n = text(code, a.as_bytes(), b.as_bytes(), &mut data).unwrap() as usize;
    assert!(n > 0 && n <= data.len());
    data.truncate(n);
    String::from_utf8(data).unwrap()
}

fn expression_type(tag: u32, child: u32, maxima: bool) -> u32 {
    let code = ct_ffi::ffi::ct_expr_type(tag, child, maxima as u32).unwrap();
    assert_ne!(code, 0);
    code
}

fn expression_value(
    tag: u32,
    child: Option<Ty>,
    count: u32,
    maxima: bool,
    site: Span,
) -> Result<Ty, TypeError> {
    let code = expression_type(tag, child.as_ref().map_or(12, ag::tag), maxima);
    Ok(match code {
        3 => Ty::Number,
        4 => Ty::String,
        5 => Ty::Bool,
        7 => Ty::Option(Box::new(child.unwrap_or(Ty::Unknown))),
        8 => Ty::List(Box::new(child.unwrap())),
        9 => Ty::BoundedList(Box::new(child.unwrap()), count),
        12 => Ty::Unknown,
        31..=35 => {
            let id = match code {
                31 | 32 => "type-template-part",
                33 => "type-named-argument",
                34 => "type-outcome-subject",
                _ => "type-arrow-position",
            };
            let name = child.as_ref().map(ToString::to_string).unwrap_or_default();
            return err(id, expression_text(code, &name, ""), site);
        }
        _ => panic!("unexpected expression type {code}"),
    })
}

fn infer_name(name: &str, span: Span, scope: &Scope, shapes: &Shapes) -> Result<Ty, TypeError> {
    use ct_ffi::ffi as k;
    let mut local = None;
    let mut data = None;
    let mut decl = None;
    let mut guess = None;
    let collections = shapes.collections.as_deref();
    let mut op = 1;
    loop {
        let reply = match op {
            1 => {
                local = scope.lookup(name);
                local.is_some()
            }
            2 | 5 => collections.is_some_and(|c| c.reads.contains(&span)),
            3 => {
                data = shapes.static_data.get(name);
                data.is_some()
            }
            4 => {
                decl = collections.and_then(|c| c.collection(name, span));
                decl.is_some()
            }
            6 => matches!(
                collections.and_then(|c| c.status(name, span)),
                Some(StatusRef::Write(_))
            ),
            7 => {
                guess = scope.suggest(name);
                guess.is_some()
            }
            8 => return Ok(local.unwrap().1.clone()),
            9 => return Ok(data.unwrap().0.clone()),
            10 => return Ok(Ty::List(Box::new(Ty::Record(decl.unwrap().shape.clone())))),
            11 => return Err(collections::window_error(name, span)),
            40..=44 => {
                let id = match op {
                    40 => "type-collection-window",
                    41 => "type-write-result-value",
                    _ => "type-unknown-name",
                };
                return err(
                    id,
                    expression_text(op, name, guess.unwrap_or_default()),
                    span,
                );
            }
            _ => panic!("invalid name service {op}"),
        };
        op = k::ct_resolve_name(op, reply as u32, name.as_bytes()).unwrap();
    }
}

fn infer_member(
    e: &Expr,
    obj: &Expr,
    field: &str,
    span: Span,
    scope: &Scope,
    shapes: &Shapes,
) -> Result<Ty, TypeError> {
    use ct_ffi::ffi as k;
    if let Some(site) = shapes.write_id_site(e) {
        let seen = scope.write_id(site).is_some();
        return match k::ct_resolve_member(1, seen as u32, field.as_bytes()).unwrap() {
            2 => Ok(Ty::String),
            45 => err(
                "type-write-result-value",
                expression_text(45, "", ""),
                obj.span(),
            ),
            _ => panic!("invalid write result"),
        };
    }
    let t = infer(obj, scope, shapes)?;
    match (
        k::ct_resolve_member(2, ag::tag(&t), field.as_bytes()).unwrap(),
        &t,
    ) {
        (3, Ty::Record(shape)) => shapes
            .field(shape, field)
            .map(|(_, t)| t.clone())
            .ok_or_else(|| shapes.unknown_field(shape, field, span)),
        (4, Ty::Option(inner)) => Err(checks::option_field_error(&t, inner, field, shapes, span)),
        (5, _) => err(
            "type-not-a-record",
            expression_text(
                47,
                &t.to_string(),
                &contract_syntax::idioms::method_fix(field),
            ),
            span,
        ),
        (46, _) => err(
            "type-not-a-record",
            expression_text(46, &t.to_string(), ""),
            span,
        ),
        _ => panic!("invalid field service"),
    }
}

fn infer_atom(e: &Expr, scope: &Scope, shapes: &Shapes) -> Result<Ty, TypeError> {
    match e {
        Expr::Number(_, span) => return expression_value(0, None, 0, false, *span),
        Expr::Str(_, span) => return expression_value(1, None, 0, false, *span),
        Expr::Template(parts, span) => {
            for p in parts {
                if let TemplatePart::Expr(x) = p {
                    let t = infer(x, scope, shapes)?;
                    expression_value(2, Some(t), 0, false, x.span())?;
                }
            }
            return expression_value(1, None, 0, false, *span);
        }
        Expr::Bool(_, span) => return expression_value(3, None, 0, false, *span),
        Expr::None(span) => return expression_value(4, None, 0, false, *span),
        Expr::List(items, span) => {
            let item = lists::literal(items, |_, x| infer(x, scope, shapes))?;
            return expression_value(
                5,
                Some(item),
                items.len().try_into().unwrap(),
                shapes.track_list_maxima,
                *span,
            );
        }
        Expr::Some(inner, span) => {
            let t = infer(inner, scope, shapes)?;
            held::value(&t, inner, "`some(…)`")?;
            return expression_value(6, Some(t), 0, false, *span);
        }
        Expr::NamedArg(_, _, span) => return expression_value(11, None, 0, false, *span),
        Expr::Hole(span) => return expression_value(19, None, 0, false, *span),
        Expr::OutcomeIs { subject, span, .. } => {
            return expression_value(20, Some(infer(subject, scope, shapes)?), 0, false, *span)
        }
        Expr::Ident(name, span) => return infer_name(name, *span, scope, shapes),
        Expr::Member(obj, field, span) => return infer_member(e, obj, field, *span, scope, shapes),
        Expr::Arrow { span, .. } => expression_value(21, None, 0, false, *span),
        _ => unreachable!("non-atomic service"),
    }
}
