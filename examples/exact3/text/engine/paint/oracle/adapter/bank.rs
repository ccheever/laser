struct PaintBank(te_ink::host::Session);
impl PaintBank {
    fn new(first: usize, end: usize, b: BreakPoint) -> Self {
        let mut bank = te_ink::host::Session::new(1).unwrap();
        bank.create(0).unwrap();
        assert!(bank
            .begin(
                0,
                paint_index(first),
                paint_index(end),
                paint_index(b.byte()),
                b.kind as u32
            )
            .unwrap());
        Self(bank)
    }
    fn project(&mut self, p: PreparedRef<'_>, start: usize, i: usize) {
        let slot = p.flow.cells[i].end_slot(paint_index(i));
        let origin = p.flow.byte(start);
        let base = u32::from(p.bidi.base);
        let level = if p.bidi.levels.is_empty() {
            base
        } else {
            p.bidi.levels[i].map_or(255, u32::from)
        };
        let original = p.bidi.original.get(i).map_or(0, |&x| x as u32);
        let class = p.bidi.classes.get(i).map_or(original, |&x| x as u32);
        assert!(self
            .0
            .project(
                0,
                slot.byte - paint_index(origin),
                paint_index(p.flow.byte(i + 1) - origin),
                slot.packed,
                paint_index(p.flow.source_start(i)),
                paint_index(p.flow.source_end(i)),
                paint_index(p.flow.style(i)),
                original,
                class,
                level
            )
            .unwrap());
    }
    fn row(&mut self, i: usize) -> [u32; 6] {
        let mut row = [0; 6];
        assert!(self.0.read(0, paint_index(i), 0, &mut row).unwrap());
        row
    }
}
impl Drop for PaintBank {
    fn drop(&mut self) {
        assert!(self.0.close(0).unwrap());
    }
}
