pub(super) type Ends = engine_k::TeEndCursor;

impl PaintJob {
    pub(super) fn find_ends(&mut self, p: PreparedRef<'_>) -> bool {
        while let Some(mut cursor) = self.ends.take() {
            let row = match engine_k::te_end_read(&cursor).unwrap().checked_sub(1) {
                None => engine_k::TeFlowSlot::default(),
                Some(index) => p.flow.cells[index as usize].end_slot(index),
            };
            let trim = match engine_k::te_end_trim(&cursor, row).unwrap() {
                0 => 0,
                at => u32::try_from(p.trim_end_at(at as usize)).unwrap(),
            };
            let spent = engine_k::te_end_tick(&mut cursor, row, trim).unwrap();
            assert!(spent >= 0);
            self.fit_end = cursor.fit as usize;
            self.places = cursor.places as usize;
            self.space = cursor.space != 0;
            if cursor.phase == 3 {
                let mut published=[0;3];
                assert!(self.ink.0.take(0,cursor.first,cursor.end,cursor.phase,cursor.fit,cursor.places,cursor.hyphen,&mut published).unwrap());
                self.fit_end=published[0] as usize;
                self.places=published[1] as usize;
                self.hyphen_end = core::num::NonZeroU32::new(published[2])
                    .map(|i| p.flow.byte(i.get() as usize));
                let scalar = |i: usize| p.flow.cells.get(i).map_or(0, |c| c.ch() as u32);
                self.skipped_space = engine_k::te_end_finish(
                    &cursor, p.base_at(self.start) as u32,
                    p.styles[0].white_space == WhiteSpace::BreakSpaces,
                    scalar(self.first), scalar(self.fit_end.wrapping_sub(1)),
                ).unwrap() as usize;
            } else {
                self.ends = Some(cursor);
            }
            if spent != 0 {
                #[cfg(test)] {
                    let phase = (spent - 1) as usize;
                    self.end_reads[phase] += 1;
                    if self.whole_walk == Some(phase) { continue; }
                }
                return true;
            }
        }
        false
    }
}
