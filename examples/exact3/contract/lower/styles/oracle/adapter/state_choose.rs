fn state_inputs<'a>(expr: &'a Expr, under: &Expr) -> (Vec<&'a Expr>, Vec<u32>, Vec<u8>, Vec<u8>) {
    let mut pending = vec![expr];
    let mut refs = vec![];
    let mut nodes = vec![];
    let mut text = vec![];
    while let Some(value) = pending.pop() {
        refs.push(value);
        let pos = text.len();
        let kind = match value {
            Expr::None(_) => 1,
            Expr::Ternary(_, a, b, _) => {
                pending.push(b);
                pending.push(a);
                2
            }
            Expr::Match {
                var, some, none, ..
            } => {
                text.extend(var.as_bytes());
                pending.push(none);
                pending.push(some);
                3
            }
            _ => 0,
        };
        nodes.extend([
            kind,
            u32::try_from(pos).unwrap(),
            u32::try_from(text.len() - pos).unwrap(),
        ]);
    }
    let mut names = vec![];
    crate::disabled_look::free_reads(under, &mut vec![], &mut names);
    let mut reads = vec![];
    for name in names {
        reads.extend(u32::try_from(name.len()).unwrap().to_le_bytes());
        reads.extend(name.as_bytes());
    }
    (refs, nodes, text, reads)
}

pub(crate) fn choose(
    condition: Expr,
    value: Expr,
    under: Expr,
    span: Span,
) -> Result<Expr, LowerError> {
    let (refs, nodes, text, reads) = state_inputs(&value, &under);
    let mut work = vec![0; 4 * refs.len()];
    let mut plan = vec![0; 4 * refs.len() + 3];
    let mut message = [0u8; 256];
    loop {
        let reply = cl_ffi::cl_styles_state_choose(
            &nodes,
            &text,
            &reads,
            matches!(&under, Expr::None(_)),
            &mut work,
            &mut plan,
            &mut message,
        )
        .unwrap();
        crate::tags::record("state_choose");
        if reply == u64::from(u32::MAX) {
            let next = plan.len().saturating_mul(2).min(u32::MAX as usize);
            assert!(next > plan.len());
            plan.resize(next, 0);
            continue;
        }
        let count = reply as u32 as usize;
        if reply >> 32 == 2 {
            let (id, detail) = std::str::from_utf8(&message[..count])
                .unwrap()
                .split_once('\0')
                .unwrap();
            assert_eq!(id, "lower-state-row");
            return err("lower-state-row", detail, value.span());
        }
        assert_eq!(reply >> 32, 1);
        let base = std::str::from_utf8(message.split(|b| *b == 0).next().unwrap()).unwrap();
        let mut stack: Vec<Box<Expr>> = vec![];
        for &word in plan[..count].iter().rev() {
            let source = refs[(word >> 4) as usize];
            let mut take = || stack.pop().unwrap();
            let expr = match word & 15 {
                1 => source.clone(),
                2 => condition.clone(),
                3 => under.clone(),
                4 => {
                    let Expr::Ternary(c, _, _, s) = source else {
                        unreachable!()
                    };
                    Expr::Ternary(c.clone(), take(), take(), *s)
                }
                5 => {
                    let Expr::Match {
                        subject, var, span, ..
                    } = source
                    else {
                        unreachable!()
                    };
                    Expr::Match {
                        subject: subject.clone(),
                        var: var.clone(),
                        some: take(),
                        none: take(),
                        span: *span,
                    }
                }
                6 => Expr::Ident(base.into(), source.span()),
                7 => Expr::Let {
                    name: base.into(),
                    value: take(),
                    body: take(),
                    span: source.span(),
                },
                8 => Expr::Ternary(take(), take(), take(), span),
                9 => Expr::Binary(BinOp::And, take(), take(), span),
                10 => Expr::Unary(contract_syntax::UnOp::Not, take(), span),
                11 => {
                    let Expr::Ternary(c, _, _, _) = source else {
                        unreachable!()
                    };
                    (**c).clone()
                }
                _ => panic!("invalid state instruction"),
            };
            stack.push(Box::new(expr));
        }
        assert_eq!(stack.len(), 1);
        return Ok(*stack.pop().unwrap());
    }
}
