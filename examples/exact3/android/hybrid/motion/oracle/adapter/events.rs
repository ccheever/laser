fn queue(&mut self, op: u32, node: u64, loan: u64, dst: &mut [u64]) -> usize {
    let space = k::ah_event_space(self.state[0]).unwrap();
    self.state.resize(u32::try_from(space).unwrap() as usize, 0);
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
        .map(|id| self.commits.take(id))
        .collect()
}
pub fn take_haptics(&mut self) -> Vec<i32> {
    let mut out = vec![0; self.state[0] as usize];
    let n = k::ah_cue_take(&mut self.state, &mut out).unwrap();
    out[..usize::try_from(n).unwrap()]
        .iter()
        .map(|&v| v as i32)
        .collect()
}
