    #[inline(never)]
    fn literal_step(
        &mut self, owner: &str, head: u32, child: Option<&Expr>, slot: u32, rows: &mut [u32],
    ) -> R<Option<u32>> {
        let (tokens, text) = self.loan.get_or_init(|| self.token_window(0, self.tokens.len()));
        let mut state = [0; 2];
        let (tag, bits) = match child {
            Some(Expr::Number(n, _)) => (0, n.to_bits()),
            Some(Expr::Str(..)) => (1, 0),
            Some(Expr::Bool(..)) => (3, 0),
            Some(Expr::Ident(..)) => (7, 0),
            _ => (u32::MAX, 0),
        };
        let at = child.map(Expr::span).unwrap_or(self.tokens[self.pos].span);
        let value = [bits as u32, (bits >> 32) as u32, at.line, at.col, at.end_col, at.source_id];
        let mut message = vec![];
        let mut run = |out: &mut [u8]| syntax_ffi::cs_p_literal_step(
            self.pos.try_into().unwrap(), head, tag, slot, slot, owner.as_bytes(),
            tokens, text, &value, &mut state, rows, out,
        ).unwrap();
        let mut r = run(&mut message);
        if r.status == u32::MAX {
            message.resize(1024 + owner.len() + 12 * text.len(), 0);
            r = run(&mut message);
        }
        assert_ne!(r.status, u32::MAX);
        self.pos = state[0] as usize;
        let (id, span) = match r.status {
            0 => return Ok(Some(r.value)),
            27 => return Ok(None),
            28 => ("syntax-expected-attr", at),
            30 => ("contract-style-literal", self.tokens[head as usize].span),
            31 => ("syntax-unquoted-length", Span { end_col: state[1], ..at }),
            _ => panic!("unexpected literal status"),
        };
        message.truncate(r.value as usize);
        Err(SyntaxError { id, span, message: String::from_utf8(message).unwrap() })
    }

    fn literal_line(&mut self, owner: &str) -> R<Vec<Attr>> {
        let mut rows = vec![];
        let mut values = vec![];
        let mut count = 0;
        while let Some(head) = self.literal_step(owner, u32::MAX, None, count, &mut rows)? {
            let value = self.attr_value()?;
            let value = self.apply_physical_unit(value)?;
            rows.extend([0; 3]);
            count = self.literal_step(owner, head, Some(&value), count, &mut rows)?.unwrap();
            let row = &rows[3 * (count as usize - 1)..];
            assert_eq!(row[2] as usize, self.pos);
            self.record_extent(self.tokens[row[0] as usize].span);
            values.push(Some(value));
        }
        Ok(rows[..count as usize * 3].chunks_exact(3).map(|row| {
            let token = &self.tokens[row[0] as usize];
            let TokenKind::Ident(name) = &token.kind else { unreachable!() };
            Attr {
                name: name.clone(),
                value: values[row[1] as usize].take().unwrap(),
                span: token.span,
                written: true,
            }
        }).collect())
    }
