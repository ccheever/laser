use crate::ah_k as k;

#[derive(Default)]
pub(crate) struct PoppedVisits {
    state: [u32; 1],
    bank: Vec<u64>,
}

impl PoppedVisits {
    pub(crate) fn publish(&mut self, visits: &[u64]) {
        loop {
            let need = k::ah_popped_publish(&mut self.state, &mut self.bank, visits).unwrap();
            if need == 0 {
                return;
            }
            assert!(need > self.bank.len() as u64 && need <= u32::MAX as u64);
            self.bank.resize(need as usize, 0);
        }
    }

    pub(crate) fn view(&self) -> &[u64] {
        let space = self.bank.len().try_into().unwrap();
        let count = k::ah_popped_view(self.state[0], space, 0).unwrap();
        assert!(count <= space as u64);
        &self.bank[..count as usize]
    }
}
