use super::gc;
pub(super) struct DeltaWriter(Vec<u8>);
impl DeltaWriter {
    pub(super) fn new(attempt: u64) -> Self {
        let mut b = vec![0; 16];
        assert_eq!(gc::gc_archives_delta(&mut b, attempt).unwrap(), 16);
        Self(b)
    }
    pub(super) fn push_span(&mut self, raw: &[u8]) -> (u32, u32, u64) {
        let pos = u32::try_from(self.0.len()).unwrap();
        self.0.resize(self.0.len() + 5 + raw.len(), 0);
        let end = gc::gc_archives_push(raw, &mut self.0, pos).unwrap();
        self.0.truncate(end as usize);
        (pos, end - pos, gc::gc_archives_hash(raw).unwrap())
    }
    pub(super) fn finish(self) -> Vec<u8> {
        self.0
    }
}
