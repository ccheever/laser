use crate::clock_owner::host::Session;
use std::cell::RefCell;

pub(crate) struct Rows(RefCell<Session>);
// SAFETY: The generated session owns scalar records and arenas with no
// external pointers. It is moved exclusively, never shared without the
// sink mutex. No borrowed slice survives a call. RefCell prevents reentry.
unsafe impl Send for Rows {}
impl Default for Rows {
    fn default() -> Self {
        let mut session = Session::new(1).unwrap();
        session.create(0).unwrap();
        Self(RefCell::new(session))
    }
}
impl Rows {
    pub(crate) fn exchange(&self, q: &mut [u64], text: &[u8], dst: &mut [u8]) -> u32 {
        self.0.borrow_mut().exchange(0, q, text, dst).unwrap()
    }
    pub(crate) fn retain(&self, q: &mut [u64]) -> u32 {
        self.0.borrow_mut().retain(0, q).unwrap()
    }
}
