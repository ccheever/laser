struct Access<'w>(&'w RefCell<crate::guard_owner::host::Session>, u32, bool);

impl Drop for Access<'_> {
    fn drop(&mut self) {
        assert!(self.0.borrow_mut().close(0, self.1, self.2).unwrap());
    }
}
