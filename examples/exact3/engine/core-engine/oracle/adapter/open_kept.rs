    fn open_kept(&mut self, url: &str, kept: &[u8]) -> Result<String, Refusal> {
        self.ce_boot(url, None, kept)
    }
