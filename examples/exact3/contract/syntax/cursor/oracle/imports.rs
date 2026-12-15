    #[inline(never)]
    fn import_line(&mut self, start: usize, after: u32) -> R<Option<Vec<u32>>> {
        let (tokens, text) = self.loan.get_or_init(|| self.token_window(0, self.tokens.len()));
        let mut state = [0; 3];
        let mut decl = vec![0; 11];
        let mut bytes = vec![];
        let mut run = |out: &mut [u32], dst: &mut [u8]| syntax_ffi::cs_p_import_line(
            start.try_into().unwrap(), after, tokens, text, &mut state, out, dst,
        ).unwrap();
        let mut r = run(&mut decl, &mut bytes);
        if r.status == u32::MAX {
            decl.resize(3 + 2 * (self.tokens.len() - start), 0);
            bytes.resize(1024 + text.len(), 0);
            r = run(&mut decl, &mut bytes);
        }
        assert_ne!(r.status, u32::MAX);
        self.pos = state[0] as usize;
        if state[2] != u32::MAX {
            self.names.names.insert(self.tokens[start].span, self.tokens[state[2] as usize].span);
        }
        let id = match r.status {
            0 => return Ok(Some(decl)),
            16 => return Ok(None),
            8 => "syntax-expected",
            9 | 10 => "syntax-expected-name",
            11 => "syntax-expected-newline",
            14 => "syntax-expected-path",
            15 => "contract-no-imports",
            _ => panic!("unexpected import status"),
        };
        bytes.truncate(r.value as usize);
        Err(SyntaxError {
            id, message: String::from_utf8(bytes).unwrap(),
            span: self.tokens[state[1] as usize].span,
        })
    }

    fn use_decl(&mut self) -> R<UseDecl> {
        let start = self.pos;
        let span = self.tokens[start].span;
        let (decl, names) = if let Some(decl) = self.import_line(start, u32::MAX)? {
            let word = |id: u32| {
                let TokenKind::Ident(s) = &self.tokens[id as usize].kind else { unreachable!() };
                s.clone()
            };
            let names = decl[3..3 + 2 * decl[2] as usize].chunks_exact(2).map(|pair| UseName {
                name: word(pair[0]),
                alias: (pair[1] != u32::MAX).then(|| word(pair[1])),
                span: self.tokens[pair[0] as usize].span,
            }).collect();
            (decl, names)
        } else {
            let names = self.parse_grouped_use_names(span)?;
            let decl = self.import_line(start, self.pos.try_into().unwrap())?.unwrap();
            (decl, names)
        };
        let TokenKind::Str(path) = &self.tokens[decl[1] as usize].kind else { unreachable!() };
        Ok(UseDecl { names, path: path.clone(), span })
    }
