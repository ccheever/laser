    // K commits the cursor and child depth after the spelling or
    // diagnostic fits. Translate local token IDs before advancing.
    #[inline(never)]
    fn statement_request(&mut self) -> R<(u32, String, Span)> {
        let (rows, text) = self.token_window(self.pos, 5);
        let mut state = [0; 4];
        let mut bytes = vec![0; 512 + 3 * text.len()];
        let request = syntax_ffi::cs_p_statement(
            self.stmt_depth.try_into().unwrap(),
            self.at_write(),
            &rows,
            &text,
            &mut state,
            &mut bytes,
        ).unwrap();
        assert_ne!(request.status, u32::MAX);
        bytes.truncate(request.value as usize);
        let name = String::from_utf8(bytes).unwrap();
        let span = self.tokens[self.pos + state[1] as usize].span;
        if state[3] != u32::MAX {
            let at = self.tokens[self.pos + state[3] as usize].span;
            self.names.names.insert(self.peek().span, at);
        }
        self.pos += state[0] as usize;
        self.stmt_depth = state[2] as usize;
        if request.status >= 20 {
            let id = match request.status {
                20 => "syntax-statement-depth",
                21 => "syntax-expected-name",
                22 => "syntax-expected",
                23 | 24 => "syntax-expected-statement",
                _ => panic!("invalid statement request"),
            };
            return Err(SyntaxError { id, span, message: name });
        }
        Ok((request.status, name, span))
    }

    #[inline(never)]
    fn statement_close(&mut self, tag: u32, failed: bool) -> R<()> {
        let previous = usize::from(self.pos != 0);
        let (rows, text) = self.token_window(self.pos - previous, previous + 2);
        let mut state = [0; 3];
        let mut bytes = vec![0; 512 + text.len()];
        let result = syntax_ffi::cs_p_statement_close(
            tag, self.stmt_depth.try_into().unwrap(), previous as u32, failed,
            &rows, &text, &mut state, &mut bytes,
        ).unwrap();
        assert_ne!(result.status, u32::MAX);
        self.pos += state[0] as usize;
        self.stmt_depth = state[2] as usize;
        if result.status == 25 {
            bytes.truncate(result.value as usize);
            return self.err("syntax-expected-newline", String::from_utf8(bytes).unwrap());
        }
        assert_eq!(result.status, u32::from(failed));
        Ok(())
    }

    pub(super) fn stmt(&mut self, action: Span) -> R<Stmt> {
        let span = self.peek().span;
        let (tag, name, target) = self.statement_request()?;
        let child = self.statement_child(tag, name, span, target, action);
        self.statement_close(tag, child.is_err())?;
        child
    }

    #[inline(never)]
    fn statement_child(&mut self, tag: u32, name: String, span: Span, target: Span, action: Span) -> R<Stmt> {
        match tag {
            0 => Ok(Stmt::Let { name, expr: self.expr()?, span: target }),
            1 => {
                let expr = self.expr()?;
                self.record_extent(span);
                Ok(Stmt::Assign { target: name, expr, span })
            }
            2 => Ok(Stmt::Command { name, args: self.call_args()?, span }),
            3 => {
                let source = self.parse_source_target(span)?;
                self.expect_punct("(")?;
                Ok(Stmt::Send { target: name, source, args: self.call_args()?, span })
            }
            4..=6 => {
                Ok(match tag {
                    4 => Stmt::Refresh { target: name, span },
                    5 => Stmt::More { target: name, span },
                    _ => Stmt::Retry { target: name, span },
                })
            }
            7 => self.stmt_if(action),
            8 => self.stmt_match(action),
            11 => self.collection_write(action),
            _ => panic!("invalid statement child"),
        }
    }
