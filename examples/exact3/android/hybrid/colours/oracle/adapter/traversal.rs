#[derive(Default)]
pub(crate) struct Traversal {
    st: [u32; 1],
    bank: Vec<u32>,
}
impl Traversal {
    pub(crate) fn append(&mut self, ids: &[u32], action: u32, mask: u32) {
        loop {
            let need = k::ah_walk_append(&mut self.st, &mut self.bank, ids, action, mask).unwrap();
            if need == 0 {
                return;
            }
            self.bank.resize(u32::try_from(need).unwrap() as usize, 0);
        }
    }
    fn pop(&mut self) -> Option<u32> {
        let id = k::ah_walk_next(&mut self.st, &self.bank).unwrap();
        id.checked_sub(1).map(|id| u32::try_from(id).unwrap())
    }
    pub(crate) fn values(&self) -> &[u32] {
        let n = k::ah_walk_view(self.st[0], self.bank.len() as u32).unwrap();
        &self.bank[..n as usize]
    }
}
