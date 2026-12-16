use crate::ah_k as k;
// The count, IDs and rank changes belong to the shared K loan table.
// Only the opaque engine and VM objects live in Rust.
pub(crate) struct Loans<T> {
    pub(crate) count: [u32; 1],
    ids: Vec<u64>,
    pub(crate) objects: Vec<T>,
}
impl<T> Default for Loans<T> {
    fn default() -> Self {
        Self {
            count: [0],
            ids: Vec::new(),
            objects: Vec::new(),
        }
    }
}
impl<T> Loans<T> {
    pub(crate) fn insert(&mut self, id: u64, value: T) {
        loop {
            let r = k::ah_slot_change(&mut self.count, &mut self.ids, id, true).unwrap();
            assert_ne!(r, u64::MAX);
            if r as u32 == 0 {
                assert!(r >> 32 > self.ids.len() as u64);
                self.ids.resize((r >> 32) as usize, 0);
                continue;
            }
            assert_eq!(r >> 32, 0, "duplicate loan");
            self.objects.insert(r as usize - 1, value);
            break;
        }
    }
    pub(crate) fn remove(&mut self, id: u64) -> Option<T> {
        let rank = k::ah_slot_find(&self.count, &self.ids, id).unwrap();
        if rank == 0 {
            return None;
        }
        assert_eq!(
            k::ah_slot_change(&mut self.count, &mut self.ids, id, false).unwrap(),
            rank as u64
        );
        Some(self.objects.remove(rank as usize - 1))
    }
    pub(crate) fn prune(&mut self, admitted: &[u8]) {
        let mut retired = vec![0; admitted.len()];
        let n = k::ah_script_prune(&self.ids, admitted, &mut retired).unwrap();
        for &id in &retired[..n as usize] {
            self.remove(id).expect("retired loan");
        }
    }
}
