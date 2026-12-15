    #[inline(never)]
    fn signature_step(
        &mut self, head: usize, mode: u32, rows: &mut [u32], count: usize,
    ) -> R<u32> {
        let start = self.pos;
        let (tokens, text) = self.loan.get_or_init(|| self.token_window(0, self.tokens.len()));
        let mut state = [0; 2];
        let mut bytes = vec![];
        let mut run = |out: &mut [u8]| syntax_ffi::cs_p_signature_step(
            head.try_into().unwrap(), start.try_into().unwrap(), mode, count.try_into().unwrap(),
            tokens, text, rows, &mut state, out,
        ).unwrap();
        let mut r = run(&mut bytes);
        if r.status == u32::MAX {
            bytes.resize(1024 + text.len(), 0);
            r = run(&mut bytes);
        }
        assert_ne!(r.status, u32::MAX);
        self.pos = state[0] as usize;
        if start == head && state[1] != u32::MAX {
            self.names.names.insert(self.tokens[head].span, self.tokens[state[1] as usize].span);
        }
        let id = match r.status {
            32..=35 | 46 | 47 => return Ok(r.status),
            8 | 36..=39 | 45 => "syntax-expected",
            9 | 10 => "syntax-expected-name",
            40 => "syntax-duplicate-declaration",
            41 => "syntax-legacy-fn-return",
            42 => "syntax-writes-clause",
            43 => "syntax-legacy-brace-block",
            44 => "syntax-empty-block",
            48 => "syntax-expected-expression",
            _ => panic!("unexpected signature result"),
        };
        let at = if r.status == 40 { self.pos - 1 } else { self.pos };
        bytes.truncate(r.value as usize);
        Err(SyntaxError {
            id, span: self.tokens[at].span, message: String::from_utf8(bytes).unwrap(),
        })
    }

    fn signature_children(&mut self, component: Option<&str>) -> R<(String, Vec<Param>)> {
        use crate::ast::vnext::RefinementTarget;
        let head = self.pos;
        let mode = component.is_some() as u32;
        let mut rows = vec![0; 2];
        let mut params = vec![];
        let mut request = self.signature_step(head, mode, &mut rows, 0)?;
        let TokenKind::Ident(name) = self.tokens[head + 1].kind.clone() else { unreachable!() };
        while matches!(request, 32 | 33) {
            let at = rows[params.len() * 2] as usize;
            let TokenKind::Ident(param) = self.tokens[at].kind.clone() else { unreachable!() };
            let span = self.tokens[at].span;
            let ty = if rows[params.len() * 2 + 1] == u32::MAX {
                None
            } else {
                let t = self.type_expr()?;
                let target = match component {
                    Some(c) => RefinementTarget::ActionParam {
                        component: c.to_owned(), action: name.clone(), param: param.clone(),
                    },
                    None => RefinementTarget::FnParam {
                        func: name.clone(), param: param.clone(),
                    },
                };
                self.parse_optional_refinement(target)?;
                Some(t)
            };
            params.push(Param { name: param, ty, span });
            rows.extend([0, 0]);
            request = self.signature_step(head, mode, &mut rows, params.len())?;
        }
        assert_eq!(request, 34 + mode);
        Ok((name, params))
    }

    fn fn_decl(&mut self) -> R<FnDecl> {
        let head = self.pos;
        let span = self.tokens[head].span;
        let (name, params) = self.signature_children(None)?;
        let ret = self.type_expr()?;
        self.parse_optional_refinement(crate::ast::vnext::RefinementTarget::FnRet {
            func: name.clone(),
        })?;
        let body = match self.signature_step(head, 2, &mut [], 0)? {
            46 => self.parse_indented_fn_body()?,
            47 => {
                let body = self.expr()?;
                self.newline()?;
                body
            }
            _ => unreachable!(),
        };
        Ok(FnDecl { name, params, ret, body, span })
    }

    fn action(&mut self, comp_name: &str) -> R<Action> {
        let span = self.tokens[self.pos].span;
        let (name, params) = self.signature_children(Some(comp_name))?;
        let (requires, body) = self.action_body(span)?;
        Ok(Action { name, params, requires, body, span })
    }
