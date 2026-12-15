fn component_inputs(root: &Expr) -> (Vec<&Expr>, Vec<u8>, Vec<u64>) {
    let mut pending = vec![root];
    let mut refs = vec![];
    let mut kinds = vec![];
    let mut values = vec![];
    while let Some(expr) = pending.pop() {
        refs.push(expr);
        let mut bits = 0;
        kinds.push(match expr {
            Expr::None(_) => 1,
            Expr::Str(..) => 2,
            Expr::Number(n, _) => {
                bits = n.to_bits();
                3
            }
            Expr::Ternary(_, a, b, _) => {
                pending.push(b);
                pending.push(a);
                4
            }
            Expr::Match { some, none, .. } => {
                pending.push(none);
                pending.push(some);
                5
            }
            Expr::Let { body, .. } => {
                pending.push(body);
                6
            }
            _ => 0,
        });
        values.push(bits);
    }
    (refs, kinds, values)
}

pub(crate) fn component(value: &Expr, name: &str, index: usize) -> Result<Expr, LowerError> {
    let (refs, kinds, values) = component_inputs(value);
    let mut stack = vec![0; 2 * refs.len()];
    let mut plan = vec![0; 3 * refs.len()];
    let n = cl_ffi::cl_styles_component(
        name.as_bytes(),
        &kinds,
        &values,
        index.try_into().unwrap(),
        &mut stack,
        &mut plan,
    )
    .unwrap();
    crate::tags::record("component");
    assert_eq!(n as usize, plan.len());
    let mut results = vec![None; stack[0] as usize];
    for (step, loans) in plan.chunks_exact(3).zip(stack.chunks_exact(2)) {
        let target = loans[1] as usize;
        let at = step[0] as usize;
        let expr = refs[at];
        let span = expr.span();
        let slot = step[2] as usize;
        let text = || match expr {
            Expr::Str(s, _) => s.as_str(),
            _ => unreachable!(),
        };
        let result = match step[1] {
            0 => expr.clone(),
            1 => columns_longhand(name, text(), span)?,
            2 => vertical_align(text(), span)?[slot].clone(),
            3 => Expr::Str("baseline".into(), span),
            4 => font(text(), span)?[slot].clone(),
            5 => Expr::Str(timeline(name, text(), span)?[slot].clone(), span),
            6 => {
                font("", span)?;
                expr.clone()
            }
            op @ (7 | 12 | 13) => {
                let mut dst = vec![0; 1024 + 5 * name.len()];
                let len =
                    cl_ffi::cl_styles_component_error(name.as_bytes(), op, values[at], &mut dst)
                        .unwrap();
                crate::tags::record("component_error");
                let (id, detail) = std::str::from_utf8(&dst[..len as usize])
                    .unwrap()
                    .split_once('\0')
                    .unwrap();
                let id = match id {
                    "lower-css-shorthand" => "lower-css-shorthand",
                    "lower-attr-value" => "lower-attr-value",
                    _ => unreachable!(),
                };
                return crate::err(id, detail, span);
            }
            8 => columns(text(), span)?[slot].clone(),
            9 => Expr::Str(text_box(name, text(), span)?[slot].clone(), span),
            10 => Expr::Str(decoration(text(), span)?, span),
            11 => crate::lower_style_k::border_part(name, text(), span, step[2])?,
            14 => {
                let Expr::Ternary(cond, ..) = expr else {
                    unreachable!()
                };
                let b = results[loans[0] as usize].take().unwrap();
                let a = results[target].take().unwrap();
                Expr::Ternary(cond.clone(), Box::new(a), Box::new(b), span)
            }
            15 => {
                let Expr::Match { subject, var, .. } = expr else {
                    unreachable!()
                };
                let none = results[loans[0] as usize].take().unwrap();
                let some = results[target].take().unwrap();
                Expr::Match {
                    subject: subject.clone(),
                    var: var.clone(),
                    some: Box::new(some),
                    none: Box::new(none),
                    span,
                }
            }
            16 => {
                let Expr::Let { name, value, .. } = expr else {
                    unreachable!()
                };
                Expr::Let {
                    name: name.clone(),
                    value: value.clone(),
                    body: Box::new(results[target].take().unwrap()),
                    span,
                }
            }
            _ => unreachable!(),
        };
        assert!(results[target].replace(result).is_none());
    }
    let root = results[0].take().unwrap();
    assert!(results.iter().all(Option::is_none));
    Ok(root)
}
