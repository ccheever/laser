    pub(super) fn fresh_opt_var(&mut self) -> String {
        let mut bytes = [0;16];
        let n = syntax_ffi::cs_p_option_binder(
            std::slice::from_mut(&mut self.opt_seq), &mut bytes
        ).unwrap();
        String::from_utf8(bytes[..n as usize].to_vec()).unwrap()
    }

    pub(super) fn skip_newlines(&mut self) {
        self.consume_line(0).unwrap();
    }

    #[inline(never)]
    pub(super) fn consume_line(&mut self, mode: u32) -> R<bool> {
        let (rows, text) = self.loan.get_or_init(|| self.token_window(0, self.tokens.len()));
        let mut bytes = Vec::new();
        let request = |out: &mut [u8]| syntax_ffi::cs_p_line(
            mode, self.pos.try_into().unwrap(), rows, text, out,
        ).unwrap();
        let mut r = request(&mut bytes);
        if r.status == u32::MAX {
            bytes.resize(512 + text.len(), 0);
            r = request(&mut bytes);
        }
        if r.status == 11 {
            bytes.truncate(r.value as usize);
            return self.err("syntax-expected-newline", String::from_utf8(bytes).unwrap());
        }
        assert!(r.status <= 1);
        self.pos = r.value as usize;
        Ok(r.status == 1)
    }

    pub(super) fn item_end(&mut self) -> R<()> {
        self.consume_line(3).map(|_| ())
    }
