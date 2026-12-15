    #[inline(never)]
    fn call_step(&mut self, child: u32, state: &mut [u32; 5], items: &mut [u32]) -> R<Option<String>> {
        let (tokens, text) = self.loan.get_or_init(|| self.token_window(0, self.tokens.len()));
        let mut bytes = vec![];
        let mut run = |out: &mut [u8]| syntax_ffi::cs_p_call_step(
            self.pos.try_into().unwrap(), self.last.try_into().unwrap(), child,
            tokens, text, state, items, out,
        ).unwrap();
        let mut r = run(&mut bytes);
        if r.status == u32::MAX {
            bytes.resize(512 + 2 * text.len(), 0);
            r = run(&mut bytes);
        }
        assert_ne!(r.status, u32::MAX);
        self.pos = state[2] as usize;
        self.last = state[3] as usize;
        bytes.truncate(r.value as usize);
        let message = String::from_utf8(bytes).unwrap();
        let id = match r.status {
            0 => return Ok(Some(message)),
            26 => return Ok(None),
            8 => "syntax-expected",
            25 => "syntax-named-argument",
            _ => panic!("invalid call state"),
        };
        Err(SyntaxError { id, message, span: self.peek().span })
    }

    fn call_args(&mut self) -> R<Vec<Expr>> {
        let mut state = [0; 5];
        let mut items = vec![];
        let mut values = vec![];
        loop {
            let start = self.pos;
            let Some(name) = self.call_step(u32::MAX, &mut state, &mut items)? else { break };
            let mut value = if !name.is_empty() {
                let span = self.tokens[state[4] as usize].span;
                let inner = self.expr()?;
                let mut fields = [0; 4];
                let row = syntax_ffi::cs_p_named_row(
                    self.last.try_into().unwrap(), 1, 2, 3, &mut fields,
                ).unwrap();
                assert_eq!((row.status, row.value), (0, 11));
                self.last = fields[3].try_into().unwrap();
                Expr::NamedArg(name, Box::new(inner), span)
            } else if self.arrow_ahead() {
                self.arrow()?
            } else {
                self.expr()?
            };
            if matches!(value, Expr::NamedArg(..)) { self.record_expression(start, &mut value); }
            let child = values.len().try_into().unwrap();
            values.push(Some(value));
            items.push(0);
            if self.call_step(child, &mut state, &mut items)?.is_none() { break; }
        }
        Ok(items[..state[0] as usize].iter().map(|&id| values[id as usize].take().unwrap()).collect())
    }
