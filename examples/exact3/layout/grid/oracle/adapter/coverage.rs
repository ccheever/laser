// Borrow the live placement owner. No delta is copied into a Rust collection.
impl Placement {
    pub(crate) fn covered_line(&self, axis: usize, line: i64) -> Option<i64> {
        let mut dst = [0];
        let mut session = self.occupied.session.as_ref().unwrap().borrow_mut();
        match session.coverage(0, axis as u32, line, &mut dst).unwrap() {
            1 => None,
            2 => Some(dst[0]),
            _ => panic!("invalid grid coverage loan"),
        }
    }
}
