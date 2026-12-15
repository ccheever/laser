    #[inline(never)]
    fn token_position(&self) -> (usize, usize) {
        let r = syntax_ffi::cs_p_position(
            self.pos.try_into().unwrap(), self.tokens.len().try_into().unwrap(),
        ).unwrap();
        (r.status as usize, r.value as usize)
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.token_position().0]
    }

    fn peek_kind(&self) -> &TokenKind { &self.peek().kind }

    fn peek2(&self) -> &TokenKind {
        let id = syntax_ffi::cs_p_lookahead(
            self.pos.try_into().unwrap(), self.tokens.len().try_into().unwrap(),
        ).unwrap();
        &self.tokens[id as usize].kind
    }

    fn next(&mut self) -> Token {
        let (at, after) = self.token_position();
        self.pos = after;
        self.tokens[at].clone()
    }

    #[inline(never)]
    fn token_word(&self, mode: u32, word: &str) -> (bool, usize) {
        let (rows, text) = self.loan.get_or_init(|| self.token_window(0, self.tokens.len()));
        let r = syntax_ffi::cs_p_word(
            mode, self.pos.try_into().unwrap(), rows, text, word.as_bytes(),
        ).unwrap();
        assert!(r.status <= 1);
        (r.status != 0, r.value as usize)
    }

    fn at_ident(&self, word: &str) -> bool { self.token_word(0, word).0 }

    fn at_punct(&self, word: &str) -> bool { self.token_word(1, word).0 }

    fn eat_punct(&mut self, word: &str) -> bool {
        let (hit, after) = self.token_word(2, word);
        self.pos = after;
        hit
    }
