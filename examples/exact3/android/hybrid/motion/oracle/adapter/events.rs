fn queue(&mut self, op: u32, node: u64, loan: u64, dst: &mut [u64]) -> usize {
    let n = self.state[0] as usize;
    self.state.resize(2 + 3 * (n + 1), 0);
    k::ah_gestures_record(&mut self.state, op, node, loan, dst)
        .unwrap()
        .try_into()
        .unwrap()
}
fn drain(&mut self, op: u32, node: u64) -> Vec<u64> {
    let mut out = vec![0; self.state[0] as usize];
    let n = self.queue(op, node, 0, &mut out);
    out.truncate(n);
    out
}
pub fn take_commits(&mut self) -> Vec<GestureCommit> {
    self.drain(13, 0)
        .into_iter()
        .map(|id| self.loans.remove(&id).unwrap())
        .collect()
}
pub fn take_haptics(&mut self) -> Vec<i32> {
    self.drain(14, 0).into_iter().map(|v| v as i32).collect()
}
