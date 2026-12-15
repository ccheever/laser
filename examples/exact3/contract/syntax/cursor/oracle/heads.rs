    #[inline(never)]
    fn declaration_head(&self, routes: bool) -> R<u32> {
        let (tokens, text) = self.loan.get_or_init(|| self.token_window(0, self.tokens.len()));
        let mut bytes = vec![];
        let run = |out: &mut [u8]| syntax_ffi::cs_p_decl_head(
            self.pos.try_into().unwrap(), routes as u32, tokens, text, out,
        ).unwrap();
        let mut r = run(&mut bytes);
        if r.status == u32::MAX {
            bytes.resize(1024 + text.len(), 0);
            r = run(&mut bytes);
        }
        if r.status == 0 && r.value == 25 {
            assert!(matches!(self.peek_kind(), TokenKind::Ident(w) if LAUNCH.contains(&w.as_str())));
        }
        let id = match r.status {
            0 => return Ok(r.value),
            18 => "syntax-expected-declaration",
            19 => "syntax-legacy-shape",
            20 => "syntax-legacy-enum",
            22 => "route-duplicate",
            _ => panic!("unexpected declaration head"),
        };
        bytes.truncate(r.value as usize);
        self.err(id, String::from_utf8(bytes).unwrap())
    }

    #[inline(never)]
    fn timeline_row(&mut self, file: &mut File) -> R<()> {
        let start = self.pos;
        let span = self.tokens[start].span;
        let (tokens, text) = self.loan.get_or_init(|| self.token_window(0, self.tokens.len()));
        let prior: Vec<u32> = file.timelines.iter().map(|row| {
            let at = self.tokens.partition_point(|t| t.span.line < row.span.line);
            let col = self.tokens[at..start].iter().position(|t| t.span == row.span).unwrap();
            (at + col).try_into().unwrap()
        }).collect();
        let mut state = [0; 2];
        let mut bytes = vec![];
        let mut run = |out: &mut [u8]| syntax_ffi::cs_p_timeline_row(
            start.try_into().unwrap(), tokens, text, &prior, &mut state, out,
        ).unwrap();
        let mut r = run(&mut bytes);
        if r.status == u32::MAX {
            bytes.resize(1024 + text.len(), 0);
            r = run(&mut bytes);
        }
        assert_ne!(r.status, u32::MAX);
        self.pos = state[0] as usize;
        if state[1] != u32::MAX {
            self.names.names.insert(span, self.tokens[state[1] as usize].span);
        }
        let (id, span) = match r.status {
            0 => {
                let TokenKind::Ident(name) = &self.tokens[state[1] as usize].kind else { unreachable!() };
                file.timelines.push(TimelineDecl { name: name.clone(), span });
                return Ok(());
            }
            9 | 10 => ("syntax-expected-name", self.peek().span),
            11 => ("syntax-expected-newline", self.peek().span),
            21 => ("syntax-duplicate-declaration", span),
            _ => panic!("unexpected timeline result"),
        };
        bytes.truncate(r.value as usize);
        Err(SyntaxError { id, span, message: String::from_utf8(bytes).unwrap() })
    }
