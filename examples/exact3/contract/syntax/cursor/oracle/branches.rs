    // Keep an immutable row loan per parser, including interpolations.
    // Avoid re-encoding the remainder for each conditional arm.
    #[inline(never)]
    fn branch_request(&mut self, first: bool) -> R<(u32, usize)> {
        let (rows, text) = self.loan.get_or_init(|| self.token_window(0, self.tokens.len()));
        let mut state = [0; 3];
        let mut bytes = vec![0; 512];
        let mut request = |out: &mut [u8]| syntax_ffi::cs_p_if_suffix(
            self.pos.try_into().unwrap(), self.stmt_depth.try_into().unwrap(), first,
            rows, text, &mut state, out,
        ).unwrap();
        let mut suffix = request(&mut bytes);
        if suffix.status == u32::MAX {
            bytes.resize(512 + text.len(), 0);
            suffix = request(&mut bytes);
        }
        let at = state[1] as usize;
        self.pos = state[0] as usize;
        self.stmt_depth = state[2] as usize;
        let id = match suffix.status {
            0 | 31..=34 => return Ok((suffix.status, at)),
            20 => "syntax-statement-depth",
            25 => "syntax-expected-newline",
            35 => "syntax-legacy-else-if",
            36 => "syntax-else-keyword",
            37 => "syntax-legacy-brace-block",
            _ => panic!("invalid conditional suffix"),
        };
        bytes.truncate(suffix.value as usize);
        Err(SyntaxError {
            id, message: String::from_utf8(bytes).unwrap(), span: self.tokens[at].span,
        })
    }

    pub(super) fn stmt_if(&mut self, action: Span) -> R<Stmt> {
        let entered = self.stmt_depth;
        let result = self.branch_chain(action);
        self.stmt_depth = entered;
        result
    }

    // Child expressions and lists still have their original Rust types.
    #[inline(never)]
    fn branch_chain(&mut self, action: Span) -> R<Stmt> {
        let mut span = self.expect_word("if")?;
        let mut arms = Vec::new();
        let mut otherwise = Vec::new();
        loop {
            let first = arms.is_empty();
            let cond = self.expr()?;
            let kw = if first { "if" } else { "elif" };
            let then = self.required_block_or_brace(span, kw, |p| p.stmt(action))?;
            arms.push((span, cond, then));
            let (tag, at) = self.branch_request(first)?;
            match tag {
                31 => {
                    span = self.tokens[at].span;
                    continue;
                }
                32 => otherwise = self.required_block(span, "else", |p| p.stmt(action))?,
                33 | 34 => {
                    let mark = self.tokens[at].raw_idx.map(CstMark);
                    self.discarding(|p| {
                        if tag == 33 {
                            p.stmt(action)?;
                        } else {
                            p.required_block_or_brace(span, "else", |q| q.stmt(action))?;
                        }
                        Ok(())
                    })?;
                    self.finish(mark, SyntaxKind::SlashdashItem);
                }
                0 => {}
                _ => unreachable!(),
            }
            break;
        }
        while let Some((span, cond, then)) = arms.pop() {
            let result = Stmt::If { cond, then, otherwise, span };
            if arms.is_empty() { return Ok(result) }
            otherwise = vec![result];
        }
        unreachable!()
    }
