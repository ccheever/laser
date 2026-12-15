    #[inline(never)]
    fn declaration_result(
        &mut self, start: usize, failed: bool, previous: usize, empty: bool,
    ) -> syntax_ffi::CsResult {
        let (tokens, text) = self.loan.get_or_init(|| self.token_window(0, self.tokens.len()));
        let mut state = [0; 3];
        let mut hidden = vec![];
        let mut run = |out: &mut [u32]| syntax_ffi::cs_p_decl_result(
            start.try_into().unwrap(), self.pos.try_into().unwrap(),
            failed as u32, self.recover as u32, previous.try_into().unwrap(),
            self.recovered.len().try_into().unwrap(), empty as u32,
            self.first_refused as u32, tokens, text, &mut state, out,
        ).unwrap();
        let mut r = run(&mut hidden);
        if r.status == u32::MAX {
            hidden.resize(2 * (self.tokens.len() - start), 0);
            r = run(&mut hidden);
        }
        assert_ne!(r.status, u32::MAX);
        self.pos = state[0] as usize;
        self.first_refused = state[2] != 0;
        let word = |id: u32| {
            let TokenKind::Ident(s) = &self.tokens[id as usize].kind else { unreachable!() };
            s.clone()
        };
        for pair in hidden[..2 * state[1] as usize].chunks_exact(2) {
            self.hidden.push(Hidden {
                name: word(pair[1]), kind: word(pair[0]), component: None, lines: None,
            });
        }
        r
    }
