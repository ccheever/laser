struct UploadLoans {
    words: Vec<u32>,
    bytes: Vec<u8>,
}
impl UploadLoans {
    fn new() -> Self {
        let mut loans = Self {
            words: vec![0; 3],
            bytes: vec![],
        };
        loans.clear();
        loans
    }
    fn clear(&mut self) {
        assert!(gp_driver::gp_pending_clear(&mut self.words).unwrap());
    }
    fn push(&mut self, u: GlyphUpload) {
        self.words.resize(10 + 7 * self.words[1] as usize, 0);
        self.bytes.resize(self.words[2] as usize + u.bytes.len(), 0);
        assert!(
            gp_driver::gp_pending_push(
                &mut self.words,
                &mut self.bytes,
                u.format as u32,
                u.x,
                u.y,
                u.width,
                u.height,
                &u.bytes
            )
            .unwrap()
        );
    }
    fn drain(&mut self) -> Vec<GlyphUpload> {
        let mut dst = vec![];
        let mut row = [0; 7];
        while gp_driver::gp_pending_next(&mut self.words, &mut row).unwrap() {
            let [format, x, y, width, height, at, n] = row;
            dst.push(GlyphUpload {
                format: [GlyphFormat::Alpha8, GlyphFormat::Rgba8][format as usize],
                x,
                y,
                width,
                height,
                bytes: self.bytes[at as usize..(at + n) as usize].to_vec(),
            });
        }
        dst
    }
}
