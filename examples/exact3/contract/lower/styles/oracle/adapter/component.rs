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
    let mut results = Vec::<Expr>::new();
    for step in plan.chunks_exact(3) {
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
            11 => {
                let part = border(name, text(), span)?[slot].clone();
                let mut bits = [0];
                let kind = if slot == 0 {
                    crate::tags::record("component_width");
                    cl_ffi::cl_styles_component_width(part.as_bytes(), &mut bits).unwrap()
                } else {
                    0
                };
                match kind {
                    0 => Expr::Str(part, span),
                    1 => Expr::Number(f64::from_bits(bits[0]), span),
                    _ => panic!("invalid border component"),
                }
            }
            14 => {
                let Expr::Ternary(cond, ..) = expr else {
                    unreachable!()
                };
                let b = results.pop().unwrap();
                let a = results.pop().unwrap();
                Expr::Ternary(cond.clone(), Box::new(a), Box::new(b), span)
            }
            15 => {
                let Expr::Match { subject, var, .. } = expr else {
                    unreachable!()
                };
                let none = results.pop().unwrap();
                let some = results.pop().unwrap();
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
                    body: Box::new(results.pop().unwrap()),
                    span,
                }
            }
            _ => unreachable!(),
        };
        results.push(result)
    }
    assert_eq!(results.len(), 1);
    Ok(results.pop().unwrap())
}
