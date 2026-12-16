// The host pins the vector and turns a resolved K span into Rust slice loans.
// Table lookup and private-page preparation are PagedVec services in paged.rs.
use super::*;
use crate::k::{self, GsRowLoan};

impl<T: Data + Copy + 'static> PagedVec<T> {
    fn page_loan(&self, start: u32) -> Option<(GsRowLoan, *const T)> {
        if !k::gs_paged_contains(start, self.len).unwrap() {
            return None;
        }
        let table = self.leaf(start).table.as_ref().unwrap();
        let ptr = table.slot(0).ptr;
        // SAFETY: the retained leaf owns all eight initialized presence words.
        let words = unsafe { Kind::mask(ptr) }.each_ref().map(|word| word.get());
        let width = self.kind.rows;
        let loan = k::gs_paged_loan(&words[..width / 64], start, self.len, width as u32).unwrap();
        match loan.count {
            0 => None,
            u32::MAX => panic!("read a dense page span; use indexed reads for sparse rows"),
            _ => {
                // SAFETY: K accepted a present range of this leaf's initialized T rows.
                let first = unsafe { table.kind.row(ptr, loan.first as usize).cast::<T>() };
                Some((loan, first))
            }
        }
    }

    pub fn read_page(&self, start: u32) -> Option<&[T]> {
        let (loan, ptr) = self.page_loan(start)?;
        // SAFETY: the borrow of self pins this checked range.
        Some(unsafe { std::slice::from_raw_parts(ptr, loan.count as usize) })
    }

    pub fn write_page(&mut self, start: u32) -> Option<PagedPage<'_, T>> {
        let (loan, _) = self.page_loan(start)?;
        Some(PagedPage { values: self, loan, ptr: std::ptr::null_mut() })
    }
}

pub struct PagedPage<'a, T: Data + Copy + 'static> {
    values: &'a mut PagedVec<T>,
    loan: GsRowLoan,
    // Keep pointer provenance on the Rust side of the ABI.
    ptr: *mut T,
}

impl<T: Data + Copy + 'static> Deref for PagedPage<'_, T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        self.values.read_page(self.loan.start).unwrap()
    }
}

impl<T: Data + Copy + 'static> DerefMut for PagedPage<'_, T> {
    fn deref_mut(&mut self) -> &mut [T] {
        match k::gs_paged_write(&self.loan).unwrap() {
            1 => {
                let (ptr, _leaf) = self.values.prepare(self.loan.start);
                #[cfg(debug_assertions)]
                let marks = _leaf.marks.as_mut_slice();
                #[cfg(not(debug_assertions))]
                let marks = &mut [];
                assert!(k::gs_paged_publish(&mut self.loan, marks).unwrap());
                self.ptr = ptr;
            }
            2 => {}
            _ => unreachable!("invalid page loan"),
        }
        // SAFETY: K publishes only after prepare returns the exclusive backing.
        // The vector cannot be structurally changed during this guard's lifetime.
        assert!(!self.ptr.is_null());
        unsafe { std::slice::from_raw_parts_mut(self.ptr, self.loan.count as usize) }
    }
}
