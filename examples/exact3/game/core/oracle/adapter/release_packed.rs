struct Access<'w>(&'w Cell<u64>, bool);

impl Drop for Access<'_> {
    fn drop(&mut self) {
        let access = crate::gc::gc_resource_close(self.0.get(), self.1).unwrap();
        assert_eq!(access.status, 0);
        self.0.set(access.holds);
    }
}
