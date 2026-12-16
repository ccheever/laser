// Borrow the live builder's code pool and only the bodies it indexes.
// A resumed builder may already contain unindexed bytes.
impl PlanBuilder {
    /// Apply the Code returned by K, including any newly appended range.
    pub fn expressions_admit(&mut self, mut bytes: Vec<u8>,
        admit: impl FnOnce(&mut [u8], &[u8], &[u64]) -> u64) -> Code {
        let spans: Vec<_> = self.bodies.values()
            .map(|c| (u64::from(c.offset) << 32) | u64::from(c.len)).collect();
        let answer = admit(&mut bytes, &self.plan.code, &spans);
        let code = Code { offset: (answer >> 32) as u32, len: answer as u32 };
        assert!(code.len != 0 && code.len as usize <= bytes.len());
        if code.offset as usize == self.plan.code.len() {
            bytes.truncate(code.len as usize);
            self.plan.code.to_mut().extend_from_slice(&bytes);
            self.bodies.insert(bytes, code);
        }
        code
    }
}
