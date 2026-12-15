        let span = first.span;
        let inputs = crate::tags::attrs::Stream::attrs(&base);
        let mut conditions = [0; 10];
        let request = cl_ffi::cl_styles_state_conditions(&inputs.data, 0, &mut conditions).unwrap();
        crate::tags::record("state_conditions");
        if request != 0 {
            let v = &base[request as usize-1].value;
            let mut asm = Asm::new();
            let mut locals = locals;
            let ty = expr::compile(self, &mut asm, v, scope, &mut locals)?;
            let reply = if matches!(ty, Ty::Bool) { 1 } else { 2 };
            assert_eq!(cl_ffi::cl_styles_state_conditions(&inputs.data, reply, &mut conditions).unwrap(), 0);
        }
        let disabled = conditions[0].checked_sub(1).map(|i| base[i as usize].value.clone());
        let mut checked: Option<Expr> = None;
        for pair in conditions[2..].chunks_exact(2) {
            if pair[0] == 0 { continue }
            let v = base[pair[0] as usize-1].value.clone();
            let sp = v.span();
            let value = match pair[1] & 7 {
                1 => v,
                2 => Expr::Bool(false, sp),
                3 => Expr::Bool(true, sp),
                4 => Expr::Binary(BinOp::Eq, Box::new(v), Box::new(Expr::Str("true".into(), sp)), sp),
                _ => panic!("invalid state instruction"),
            };
            checked = Some(if pair[1] & 8 == 0 { value } else {
                Expr::Binary(BinOp::Or, Box::new(checked.unwrap()), Box::new(value), span)
            });
        }
