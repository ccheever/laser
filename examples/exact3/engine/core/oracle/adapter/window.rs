use core::cell::RefCell;
use core_k::host::Session;

pub struct Window2D(RefCell<Session>);

fn pair(word: u64) -> (u32, u32) {
    ((word >> 32) as u32, word as u32)
}
fn result(status: u32) -> Result<(), CoreFault> {
    match status {
        0 => Ok(()),
        10 => Err(CoreFault::OutOfBounds),
        11 => Err(CoreFault::AllocationRefused),
        12 => Err(CoreFault::ResourceExhausted),
        other => panic!("K status {other}"),
    }
}
impl Window2D {
    pub fn new(
        rows: u32,
        cols: u32,
        sticky_rows: u32,
        sticky_cols: u32,
    ) -> Result<Self, CoreFault> {
        let mut s = Session::new(1).map_err(|_| CoreFault::AllocationRefused)?;
        s.create(0).unwrap();
        result(s.open(0, rows, cols, sticky_rows, sticky_cols).unwrap())?;
        Ok(Self(RefCell::new(s)))
    }
    fn axis(&self, rows: bool, limits: bool) -> (u32, u32) {
        pair(self.0.borrow_mut().axis(0, rows, limits).unwrap())
    }
    pub fn visible_rows(&self) -> Range<u32> {
        let (a, b) = self.axis(true, false);
        a..b
    }
    pub fn visible_cols(&self) -> Range<u32> {
        let (a, b) = self.axis(false, false);
        a..b
    }
    pub fn version(&self) -> u64 {
        self.0.borrow_mut().version(0).unwrap()
    }
    pub fn realized_count(&self) -> usize {
        self.0.borrow_mut().realized_count(0).unwrap() as usize
    }
    pub fn cell_id(&self, coord: CellCoord) -> Option<CellId> {
        let id = self
            .0
            .borrow_mut()
            .cell_id(0, coord.row, coord.col)
            .unwrap();
        (id != 0).then_some(CellId(id))
    }
    pub fn scroll_step(
        &mut self,
        rows: Range<u32>,
        cols: Range<u32>,
    ) -> Result<Window2DDelta, CoreFault> {
        let s = self.0.get_mut();
        result(
            s.scroll_step(0, rows.start, rows.end, cols.start, cols.end)
                .unwrap(),
        )?;
        let woke_engine = s.woke(0).unwrap();
        let mut copy = |left| {
            (0..s.change_count(0, left).unwrap())
                .map(|i| {
                    let (row, col) = pair(s.change(0, i, left, false).unwrap());
                    (
                        CellCoord { row, col },
                        CellId(s.change(0, i, left, true).unwrap()),
                    )
                })
                .collect()
        };
        Ok(Window2DDelta {
            woke_engine,
            entered: copy(false),
            left: copy(true),
        })
    }
}
impl Clone for Window2D {
    fn clone(&self) -> Self {
        let (r, s) = self.axis(true, true);
        let (c, t) = self.axis(false, true);
        let mut dest = Self::new(r, c, s, t).unwrap();
        let rows = self.visible_rows();
        let cols = self.visible_cols();
        let count = self.realized_count() as u32;
        let partial = self.0.borrow_mut().sparse(0).unwrap();
        let words = self.0.borrow_mut().copy_words(0).unwrap();
        assert!(dest
            .0
            .get_mut()
            .restore_map(0, rows.start, rows.end, cols.start, cols.end, count, partial)
            .unwrap());
        let revision = self.version();
        for i in 0..=words {
            let word = self.0.borrow_mut().copy_word(0, i).unwrap();
            assert!(dest.0.get_mut().restore_word(0, i, word, revision).unwrap());
        }
        dest
    }
}
impl core::fmt::Debug for Window2D {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Window2D")
            .field("version", &self.version())
            .finish_non_exhaustive()
    }
}
