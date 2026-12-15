fn packed_flags(scratch: bool, glyph: bool, blur: bool) -> u64 {
    scratch as u64 | (glyph as u64) << 1 | (blur as u64) << 2
}
impl Painter {
    // Tests and the device API access the scalar mirror. Only K edits the
    // pending creation records retained after the fixed header.
    fn state_words(&self) -> [u64; 18] {
        let pair = |id: Option<SubmissionId>| [id.is_some() as u64, id.map_or(0, |s| s.0)];
        let [a, b] = pair(self.slots[0]);
        let [c, d] = pair(self.slots[1]);
        let [e, f] = pair(self.creating);
        let [g, h] = pair(self.retiring);
        [
            self.base.into(),
            self.next,
            self.resources.is_some() as u64,
            self.peak,
            a,
            b,
            c,
            d,
            e,
            f,
            self.trimming as u64,
            g,
            h,
            self.fatal as u64,
            self.fault.is_some() as u64,
            self.pipelines,
            packed_flags(self.scratch, self.glyph_ready, self.blur_ready),
            self.flight[17],
        ]
    }

    fn edit_flight(&mut self) -> Vec<u64> {
        let header = self.state_words();
        let mut words = std::mem::take(&mut self.flight);
        words.resize(21 + 3 * header[17] as usize, 0);
        words[..18].copy_from_slice(&header);
        words
    }
}
