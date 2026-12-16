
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

    fn private_row(&self) -> *mut C {
        let kind = self.column.kind();
        let offset = kind.offset as u64;
        let bytes = offset + kind.page_bytes();
        let at = crate::k::gs_guard_offset(&self.loan, offset, kind.size as u64, bytes).unwrap();
        assert!(at <= bytes);
        let page = self.column.page((self.loan.start / self.loan.width) as usize);
        assert!(!page.is_null());
        // SAFETY: the loan pins this private backing. K validated the
        // row offset for the column layout, including a zero-sized C.
        unsafe { page.add(at as usize).cast() }
    }

    fn prepare(&mut self, differs: bool, mark: bool) -> bool {
        let mut next = self.loan;
        let action = crate::k::gs_guard_write(&mut next, differs, mark).unwrap();
        self.apply_write(next, action)
    }

    fn apply_write(&mut self, next: crate::k::GsRowLoan, action: u32) -> bool {
        match action {
            0 => {}
            1 => return false,
            2 => {
                #[cfg(debug_assertions)]
                self.guard_watch(false);
                // SAFETY: a hold on this row excludes all conflicting accesses.
                unsafe { self.column.write_as::<C>(self.loan.start); }
            }
            3 => { self.column.touch(self.loan.start); }
            _ => unreachable!("invalid guard transition"),
        }
        self.loan = next;
        true
    }
}
