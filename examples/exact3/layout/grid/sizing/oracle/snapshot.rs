// Only linked into the trace driver. Read the six fields inspected by the Rust oracle.
impl AxisSizing {
    pub(crate) fn snapshot(&self, index: usize) -> [i64; 6] {
        let mut dst = [0; 6];
        assert!(self
            .session
            .borrow_mut()
            .read(0, index.try_into().unwrap(), &mut dst)
            .unwrap());
        dst.map(|x| x as i64)
    }
}
