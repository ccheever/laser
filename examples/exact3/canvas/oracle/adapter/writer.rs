/// A list and its packed K writer state.
#[derive(Debug, Clone)]
pub struct Writer {
    bytes: Vec<u8>,
    state: u64,
}
impl Default for Writer {
    fn default() -> Self {
        Self::new()
    }
}
impl Writer {
    /// Begin an empty list.
    pub fn new() -> Self {
        Self::with_capacity(256)
    }
    /// Reserve up to the list limit.
    pub fn with_capacity(bytes: usize) -> Self {
        let mut bytes =
            Vec::with_capacity(ffi::canvas_writer_capacity(bytes as u64).unwrap() as usize);
        bytes.resize(HEADER, 0);
        let state = ffi::canvas_writer_new(&mut bytes).unwrap().into();
        Self { bytes, state }
    }
    /// Append one record.
    pub fn op(&mut self, op: Op, operands: &[f64]) {
        debug_assert!(op.arity().is_none_or(|n| n == operands.len()));
        let values: Vec<_> = operands.iter().map(|v| v.to_bits()).collect();
        self.bytes.resize(self.len() + 8 + 8 * values.len(), 0);
        self.state =
            ffi::canvas_writer_push(&mut self.bytes, self.state, op as u32, &values).unwrap();
        assert_eq!(self.len(), self.bytes.len());
    }
    /// Records written.
    pub fn ops(&self) -> usize {
        ffi::canvas_writer_info(self.state, 1).unwrap() as usize
    }
    /// Bytes published.
    pub fn len(&self) -> usize {
        ffi::canvas_writer_info(self.state, 0).unwrap() as usize
    }
    /// Whether there are any records.
    pub fn is_empty(&self) -> bool {
        ffi::canvas_writer_info(self.state, 2).unwrap() != 0
    }
    /// Transfer published storage.
    pub fn finish(mut self) -> Vec<u8> {
        self.bytes.truncate(self.len());
        self.bytes
    }
}
