impl Store {
    pub fn schema_windows(
        &self,
        slot: usize,
        probe: fn(&[u64], &[u64], &[u64], &[u64], u64, bool, bool, bool, &mut [u8]) -> (u32, u64, u64, u64),
        since: u64,
    ) -> impl Iterator<Item = (u32, bool)> + '_ {
        self.shared.whole();
        let col = &self.columns[slot];
        let fb = self.fallback_of(col);
        let pages = col.schema_extent().max(fb.map_or(0, Column::schema_extent));
        let words = col.page_rows() / 64;
        let mut next = 0;
        let mut order = [0; 64];
        let mut count = 0;
        let mut cursor = 0;
        let mut live = 0;
        std::iter::from_fn(move || loop {
            if cursor < count {
                let row = u32::from(order[cursor]);
                cursor += 1;
                return Some((((next - 1) * 64) as u32 + row, (live >> row) & 1 != 0));
            }
            if next == pages * words {
                return None;
            }
            let (page, w) = (next / words, next % words);
            let (a, left) = col.schema_window(page, w);
            let (b, right) = fb.map_or(([0; 8], [0; 64]), |f| f.schema_window(page, w));
            let (changed, present, scanned, probes) = probe(
                &a,
                &b,
                &left,
                &right,
                since,
                w == 0,
                self.work().fault(Fault::ExcessMarkScan),
                self.work().fault(Fault::ProbeEveryMark),
                &mut order,
            );
            self.work().add(Count::MarkPagesProbed, scanned);
            self.work().add(Count::RowMarksProbed, probes);
            count = changed as usize;
            cursor = 0;
            live = present;
            next += 1;
        })
    }
}
