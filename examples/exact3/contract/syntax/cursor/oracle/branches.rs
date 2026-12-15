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
        self.stmt_depth = syntax_ffi::cs_p_if_return(
            self.stmt_depth.try_into().unwrap(), entered.try_into().unwrap(),
        ).unwrap().try_into().unwrap();
        result
    }

    // Child expressions and lists still have their original Rust types.
    #[inline(never)]
    fn branch_chain(&mut self, action: Span) -> R<Stmt> {
        let mut head = self.pos;
        self.expect_word("if")?;
        let mut arms = Vec::new();
        let mut conditions = Vec::new();
        let mut lists = Vec::new();
        let mut otherwise = Vec::new();
        loop {
            let first = arms.is_empty();
            let span = self.tokens[head].span;
            let cond = self.expr()?;
            let kw = if first { "if" } else { "elif" };
            let then = self.required_block_or_brace(span, kw, |p| p.stmt(action))?;
            let count = conditions.len().try_into().unwrap();
            let body = lists.len().try_into().unwrap();
            arms.resize(arms.len() + 3, 0);
            let added = syntax_ffi::cs_p_if_then(
                head.try_into().unwrap(), count, body, count, &mut arms,
            ).unwrap();
            assert_eq!((added.status, added.value), (0, count + 1));
            conditions.push(Some(cond));
            lists.push(Some(then));
            let (tag, at) = self.branch_request(first)?;
            match tag {
                31 => {
                    head = at;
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
        let tail = lists.len().try_into().unwrap();
        lists.push(Some(otherwise));
        let mut rows = vec![0; conditions.len() * 4];
        let folded = syntax_ffi::cs_p_if_chain(&arms, tail, &mut rows).unwrap();
        assert_eq!((folded.status, folded.value), (7, tail));
        for row in rows.chunks_exact(4) {
            let item = Stmt::If {
                cond: conditions[row[0] as usize].take().unwrap(),
                then: lists[row[1] as usize].take().unwrap(),
                otherwise: lists[row[2] as usize].take().unwrap(),
                span: self.tokens[row[3] as usize].span,
            };
            lists.push(Some(vec![item]));
        }
        Ok(lists.pop().unwrap().unwrap().pop().unwrap())
    }
