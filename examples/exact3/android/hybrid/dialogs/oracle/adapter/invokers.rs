#[derive(Default)]
pub(crate) struct Invokers {
    st: [u32; 1],
    bank: Vec<u32>,
}
impl Invokers {
    fn push(&mut self, p: PendingInvokerTransition) {
        self.append(p.target, p.command)
    }
    fn append(&mut self, node: u32, value: u32) {
        loop {
            let need = k::ah_invoker_defer(&mut self.st, &mut self.bank, node, value).unwrap();
            if need == 0 {
                break;
            }
            self.bank.resize(u32::try_from(need).unwrap() as usize, 0);
        }
    }
    fn pairs(&self) -> &[u32] {
        let n = k::ah_invoker_view(self.st[0], self.bank.len() as u32).unwrap();
        &self.bank[..n as usize]
    }
    pub(crate) fn is_empty(&self) -> bool {
        self.pairs().is_empty()
    }
    fn take(&mut self) -> Vec<u32> {
        let n = k::ah_invoker_detach(&mut self.st, self.bank.len() as u32).unwrap();
        let mut detached = std::mem::take(&mut self.bank);
        assert!(n as usize <= detached.len());
        detached.truncate(n as usize);
        detached
    }
}
