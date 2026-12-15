// The session retains one opaque loan per K set. It never interprets
// a word, inserts a key, or chooses which nodes survive publication.
pub struct Live(Vec<u32>);

impl Live {
    pub fn new() -> Self {
        let mut live = Self(vec![u32::MAX]);
        live.clear();
        live
    }
    pub fn clear(&mut self) {
        assert!(crate::ah_k::ah_live_reset(&mut self.0).unwrap());
    }
    pub fn publish(&mut self, ids: &[u32], flags: &[u32]) {
        if self.0.len() <= ids.len() {
            self.0.resize(ids.len() + 1, 0);
        }
        assert!(crate::ah_k::ah_live_publish(&mut self.0, ids, flags).unwrap());
    }
    pub fn contains(&self, id: u32) -> bool {
        crate::ah_k::ah_live_has(&self.0, id).unwrap()
    }
}

pub fn node_index(live: &Live, events: &[u32]) -> (Vec<u32>, Vec<u32>) {
    let mut dst = vec![0; 2 * live.0.len() + events.len()];
    let mut order = vec![0; events.len()];
    let sizes = crate::ah_k::ah_live_index(&live.0, events, &mut order, &mut dst).unwrap();
    assert_ne!(sizes, u64::MAX);
    let count = (sizes >> 32) as usize;
    dst.truncate(count + sizes as u32 as usize);
    let old = dst.split_off(count);
    (dst, old)
}
