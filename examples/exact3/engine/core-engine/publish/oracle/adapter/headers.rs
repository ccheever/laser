// The only persistent field is the K owner. All buffers here are call grants.
pub(super) struct HeaderStore(Session);

impl Default for HeaderStore {
    fn default() -> Self {
        Self(session())
    }
}

impl HeaderStore {
    fn len(&mut self) -> usize {
        self.0.header_count(0).unwrap() as usize
    }
    pub(super) fn is_empty(&mut self) -> bool {
        self.len()==0
    }
    pub(super) fn clear(&mut self) {
        assert!(self.0.header_clear(0).unwrap());
    }
    fn key(id:&exact_core::SlotId) -> u64 {
        (u64::from(id.generation)<<32)|u64::from(id.slot)
    }
    pub(super) fn contains(&mut self,id:&exact_core::SlotId) -> bool {
        let mut slots=vec![0;self.len()];
        self.0.header_has(0,Self::key(id),&mut slots).unwrap()
    }
    pub(super) fn remove(&mut self,id:&exact_core::SlotId) -> bool {
        let mut slots=vec![0;self.len()];
        self.0.header_remove(0,Self::key(id),&mut slots).unwrap()
    }
    pub(super) fn publish_headers(&mut self,resolved:&[u64]) -> Option<(Vec<u64>,Vec<u64>)> {
        let old=self.len();
        let mut slots=vec![0;old.max(resolved.len())];
        let mut ordered=vec![0;resolved.len()];
        let mut indices=vec![0;resolved.len()];
        let mut left=vec![0;old];
        let mut joined=vec![0;resolved.len()];
        let mut counts=[0;3];
        match self.0.header_update(0,resolved,&mut ordered,&mut indices,&mut slots,
                                   &mut left,&mut joined,&mut counts).unwrap() {
            1=>None,
            2=>{
                left.truncate(counts[0] as usize);
                joined.truncate(counts[1] as usize);
                Some((left,joined))
            }
            _=>panic!("invalid covered header grants"),
        }
    }
}
