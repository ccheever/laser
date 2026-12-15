fn packed_flags(scratch: bool, glyph: bool, blur: bool) -> u64 {
    scratch as u64 | (glyph as u64) << 1 | (blur as u64) << 2
}
impl Painter {
    fn state_words(&self) -> Vec<u64> {
        let mut words = vec![
            self.base as u64,
            self.next,
            self.resources.is_some() as u64,
            self.peak,
        ];
        let pair = |id: Option<SubmissionId>| [id.is_some() as u64, id.map_or(0, |s| s.0)];
        words.extend(pair(self.slots[0]));
        words.extend(pair(self.slots[1]));
        words.extend(pair(self.creating));
        words.push(self.trimming as u64);
        words.extend(pair(self.retiring));
        words.extend([
            self.fatal as u64,
            self.fault.is_some() as u64,
            self.pipelines,
            packed_flags(self.scratch, self.glyph_ready, self.blur_ready),
            self.making.len() as u64,
        ]);
        for (id, m) in &self.making {
            words.extend([id.0, m.pipelines, packed_flags(m.scratch, m.glyph, m.blur)]);
        }
        words.extend([0; 3]);
        words
    }
}
