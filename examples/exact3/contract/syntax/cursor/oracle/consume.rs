    #[inline(never)]
    fn consume_expected(&mut self, mode: u32, word: &str) -> R<Span> {
        let span = self.peek().span;
        let (rows, text) = self.loan.get_or_init(|| self.token_window(0, self.tokens.len()));
        let mut bytes = Vec::new();
        let request = |out: &mut [u8]| syntax_ffi::cs_p_consume(
            mode, self.pos.try_into().unwrap(), rows, text, word.as_bytes(), out,
        ).unwrap();
        let mut r = request(&mut bytes);
        if r.status == u32::MAX {
            bytes.resize(512 + text.len() + word.len(), 0);
            r = request(&mut bytes);
        }
        let id = match r.status {
            0 => {
                self.pos = r.value as usize;
                return Ok(span);
            }
            8 => "syntax-expected",
            9 | 10 => "syntax-expected-name",
            _ => panic!("invalid token request"),
        };
        bytes.truncate(r.value as usize);
        Err(SyntaxError { id, span, message: String::from_utf8(bytes).unwrap() })
    }

    fn expect_punct(&mut self, word: &'static str) -> R<Span> {
        self.consume_expected(0, word)
    }

    fn expect_word(&mut self, word: &'static str) -> R<Span> {
        self.consume_expected(1, word)
    }

    fn case_word(&mut self, word: &'static str) -> R<Span> {
        self.consume_expected(2, word)
    }
