    #[inline(never)]
    fn match_request(&mut self, head: u32, step: u32, arg: u32, multi: bool,
                     slots: &[u32; 3]) -> R<(u32, u32)> {
        let (tokens, text) = self.loan.get_or_init(|| self.token_window(0, self.tokens.len()));
        let mut info = [0; 3];
        let mut bytes = vec![];
        let mut ask = |out: &mut [u8]| syntax_ffi::cs_p_match_request(
            self.pos.try_into().unwrap(), head, step, arg, multi, tokens, text, slots, &mut info, out,
        ).unwrap();
        let mut r = ask(&mut bytes);
        if r.status == u32::MAX {
            bytes.resize(512 + text.len(), 0);
            r = ask(&mut bytes);
        }
        assert_ne!(r.status, u32::MAX);
        self.pos = info[0] as usize;
        if info[2] != u32::MAX {
            self.names.names.insert(self.tokens[head as usize].span, self.tokens[info[2] as usize].span);
        }
        let id = match r.status {
            0 | 43..=45 => return Ok((r.status, info[1])),
            21 => "syntax-expected-name",
            26 | 51 | 52 => "syntax-expected",
            46 | 47 => "syntax-duplicate-declaration",
            48 | 49 => "contract-match-arms",
            50 => "syntax-enum-match",
            53..=55 => "syntax-legacy-brace-block",
            _ => panic!("invalid match status"),
        };
        bytes.truncate(r.value as usize);
        Err(SyntaxError {
            id, message: String::from_utf8(bytes).unwrap(), span: self.tokens[info[1] as usize].span,
        })
    }

    fn match_ident(&self, id: u32) -> &str {
        let TokenKind::Ident(word) = &self.tokens[id as usize].kind else { unreachable!() };
        word
    }

    pub(super) fn stmt_match(&mut self, action: Span) -> R<Stmt> {
        let head = self.pos.try_into().unwrap();
        self.expect_word("match")?;
        let subject = self.expr()?;
        let multi = self.is_enum_match_ahead();
        let mut slots = [u32::MAX; 3];
        let mut bodies = Vec::new();
        let mut patterns = Vec::new();
        let retained = self.block_or_brace(|p| {
            let at = p.pos.try_into().unwrap();
            let (mode, token) = p.match_request(head, 0, 0, multi, &slots)?;
            let pattern = patterns.len().try_into().unwrap();
            if mode == 45 {
                let span = p.tokens[token as usize].span;
                patterns.push(Some(p.parse_match_pattern(span)?));
            }
            let (_, name) = p.match_request(head, mode, token, multi, &slots)?;
            let var = (name != u32::MAX).then(|| p.match_ident(name).to_owned());
            p.case_end(var.as_deref(), "statements")?;
            let body = bodies.len().try_into().unwrap();
            bodies.push(Some(p.block(|q| q.stmt(action))?));
            let mut row = [0; 3];
            assert!(syntax_ffi::cs_p_match_store(mode, token, pattern, body, at, &mut slots, &mut row).unwrap());
            Ok(row)
        })?;
        let (_, tag) = self.match_request(head, 1, retained.len().try_into().unwrap(), multi, &slots)?;
        let mut cells = [0; 4];
        assert!(syntax_ffi::cs_p_match_cells(multi, 0, 1, slots[2], head, &mut cells).unwrap());
        let span = self.tokens[cells[3] as usize].span;
        Ok(match tag {
            8 => Stmt::Match {
                subject, span,
                some: (self.match_ident(slots[0]).to_owned(), bodies[slots[1] as usize].take().unwrap()),
                none: bodies[cells[2] as usize].take().unwrap(),
            },
            9 => Stmt::MatchArms {
                subject, span, outcome: None,
                arms: retained.into_iter().map(|row| StmtMatchArm {
                    pattern: patterns[row[0] as usize].take().unwrap(),
                    body: bodies[row[1] as usize].take().unwrap(),
                    span: self.tokens[row[2] as usize].span,
                }).collect(),
            },
            _ => unreachable!(),
        })
    }
}
