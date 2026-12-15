    #[inline(never)]
    fn attr_value(&mut self) -> R<Expr> {
        let start = self.pos;
        let expr = self.expr()?;
        let Expr::Unary(op, inner, minus) = &expr else { return Ok(expr) };
        let (number, bits, at) = match **inner {
            Expr::Number(n, span) => (1, n.to_bits(), span),
            _ => (0, 0, *minus),
        };
        let mut words = [bits as u32, (bits >> 32) as u32];
        let r = syntax_ffi::cs_p_attr_fold(
            matches!(op, UnOp::Neg) as u32, number, minus.line, minus.end_col,
            at.line, at.end_col, &mut words,
        ).unwrap();
        if r.status == 0 { return Ok(expr); }
        assert_eq!(r.status, 1);
        let n = f64::from_bits(u64::from(words[0]) | (u64::from(words[1]) << 32));
        let mut value = Expr::Number(n, Span { end_col: r.value, ..*minus });
        self.record_expression(start, &mut value);
        Ok(value)
    }

    #[inline(never)]
    fn unquoted_unit(&self, attr: &str, value: &Expr) -> R<()> {
        let Expr::Number(n, at) = value else { return Ok(()) };
        let (tokens, text) = self.token_window(self.pos, 1);
        let bits = n.to_bits();
        let mut end = [0];
        let mut bytes = vec![];
        let mut run = |out: &mut [u8]| syntax_ffi::cs_p_attr_unit(
            attr.as_bytes(), bits as u32, (bits >> 32) as u32, at.line, at.end_col,
            &tokens, &text, &mut end, out,
        ).unwrap();
        let mut r = run(&mut bytes);
        if r.status == 6 {
            bytes.resize(800 + 2 * (attr.len() + text.len()), 0);
            r = run(&mut bytes);
        }
        assert_eq!(r.status, 0);
        if r.value == 0 { return Ok(()); }
        bytes.truncate(r.value as usize);
        Err(SyntaxError {
            id: "syntax-unquoted-length",
            message: String::from_utf8(bytes).unwrap(),
            span: Span { end_col: end[0], ..*at },
        })
    }
