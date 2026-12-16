
impl Column {
    pub(crate) fn held_words(&self, index: u32) -> ([u64; 8], u32) {
        let width = self.page_rows();
        let page = self.page(index as usize / width);
        let mut words = [0; 8];
        if !page.is_null() {
            // SAFETY: this table retains the page. Copy only initialized
            // presence cells. No pointer crosses the K boundary.
            let mask = unsafe { crate::Kind::mask(page) };
            for (word, cell) in words.iter_mut().zip(mask).take(width / 64) {
                *word = cell.get();
            }
        }
        (words, width as u32)
    }

    fn guard_loan(&self, index: u32) -> crate::k::GsRowLoan {
        let (mask, width) = self.held_words(index);
        let loan = crate::k::gs_guard_new(index, width, &mask[..width as usize/64]).unwrap();
        assert_eq!((loan.count, loan.start), (1, index));
        loan
    }
}

impl<C> Mut<'_, C> {
    #[cfg(debug_assertions)]
    fn guard_watch(&self, closing: bool) {
        let mask = crate::k::GsWatching {
            bits: self.column.watching.bits.get(), ..Default::default()
        };
        match crate::k::gs_guard_watch(&mask, closing).unwrap() {
            0 => {
                #[cfg(test)]
                self.column.shared.work.add(crate::Count::WatchMaskTests, 1);
            }
            1 => self.column.watch_write(self.loan.start, false),
            2 => self.column.watch_write(self.loan.start, true),
            _ => unreachable!("invalid watch effect"),
        }
    }

    fn prepare(&mut self, differs: bool, mark: bool) -> bool {
        let mut next = self.loan;
        match crate::k::gs_guard_write(&mut next, differs, mark).unwrap() {
            0 => assert!(!self.written.is_null()),
            1 => return false,
            2 => {
                #[cfg(debug_assertions)]
                self.guard_watch(false);
                // SAFETY: a hold on this row excludes all conflicting accesses.
                self.written = unsafe { self.column.write_as::<C>(self.loan.start) };
            }
            3 => self.written = self.column.touch(self.loan.start).cast(),
            _ => unreachable!("invalid guard transition"),
        }
        self.loan = next;
        true
    }
}
