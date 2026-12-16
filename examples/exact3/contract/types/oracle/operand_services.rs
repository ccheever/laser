fn operator_result(
    op: u32,
    a: &Ty,
    b: &Ty,
    left: Span,
    right: Span,
    site: Span,
    shapes: &Shapes,
) -> Result<Ty, TypeError> {
    use ct_ffi::ffi as k;
    let code = k::ct_operand_rule(op, ag::tag(a), ag::tag(b)).unwrap();
    Ok(match code {
        3 => Ty::Number,
        4 => Ty::String,
        5 => Ty::Bool,
        12 => Ty::Unknown,
        13 => {
            ids::check_eq(a, b, left, right, site, shapes)?;
            held::compared(a, b, site)?;
            if a.unify(b).is_none() {
                return Err(checks::option_compare_error(a, b, site));
            }
            Ty::Bool
        }
        14..=16 => {
            return Err(ids::refuse_op(
                ["`+`", "arithmetic", "ordering"][(code - 14) as usize],
                a,
                b,
                site,
            )
            .unwrap())
        }
        17..=23 => {
            let (a, b) = (a.to_string(), b.to_string());
            let mut data = vec![0; a.len() + b.len() + 128];
            let n = k::ct_operand_error(code, op, a.as_bytes(), b.as_bytes(), &mut data).unwrap();
            assert!(n > 0 && n as usize <= data.len());
            data.truncate(n as usize);
            return err("type-operand", String::from_utf8(data).unwrap(), site);
        }
        _ => panic!("invalid K operand reply {code}"),
    })
}

fn infer_operator(e: &Expr, scope: &Scope, shapes: &Shapes) -> Result<Ty, TypeError> {
    use ct_ffi::ffi as k;
    match e {
        Expr::Unary(op, x, site) => {
            let id = 13 + *op as u32;
            assert_eq!(k::ct_operand_context(id), Ok(3));
            if let Some(e) = calls::unquoted_token(*op, x, scope, *site) {
                return Err(e);
            }
            let t = infer(x, scope, shapes)?;
            operator_result(id, &t, &Ty::Unit, x.span(), *site, *site, shapes)
        }
        Expr::Binary(op, a, b, site) => {
            let id = *op as u32;
            let (left, right) = match k::ct_operand_context(id).unwrap() {
                1 => (infer(a, scope, shapes)?, infer(b, scope, shapes)?),
                2 => (
                    enums::operand(a, b, scope, shapes)?,
                    enums::operand(b, a, scope, shapes)?,
                ),
                _ => unreachable!(),
            };
            operator_result(id, &left, &right, a.span(), b.span(), *site, shapes)
        }
        _ => unreachable!(),
    }
}
