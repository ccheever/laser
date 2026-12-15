impl Paragraph {
    fn lc_pack_line(&self, line: &LineRecord, base: usize) -> [Vec<u64>; 6] {
        let h = vec![
            base as u64,
            line.source.start as u64,
            line.source.end as u64,
            line.origin.x.raw() as u32 as u64,
            line.origin.y.raw() as u32 as u64,
            line.used.raw() as u32 as u64,
            line.baseline.raw() as u32 as u64,
            line.forced as u64,
            (self.direction == Direction::Rtl) as u64,
        ];
        let c = self
            .controls
            .iter()
            .flat_map(|(r, c)| [r.start as u64, r.end as u64, *c as u64])
            .collect();
        let p = line
            .text_ranges
            .iter()
            .map(|r| r.source.start as u64)
            .collect();
        let e = line
            .text_ranges
            .iter()
            .map(|r| r.source.end as u64)
            .collect();
        let starts = line.glyphs.iter().map(|g| g.source.start as u64).collect();
        let g = line
            .glyphs
            .iter()
            .flat_map(|g| {
                [
                    g.source.end as u64,
                    g.position.x.raw() as u32 as u64,
                    g.position.y.raw() as u32 as u64,
                    g.glyph.advance.to_bits() as u64,
                ]
            })
            .collect();
        [h, c, p, e, starts, g]
    }
}
