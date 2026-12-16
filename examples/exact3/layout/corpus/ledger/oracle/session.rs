// The corpus Browser combines spawn with the ready line, send with the
// matching reply and closing stdin with waiting for the child.
struct Session {
    child: Option<Browser>,
    state: [u64; 6],
}
fn step(state: &mut [u64; 6], op: u32, failed: bool, count: usize) -> i32 {
    crate::lc::lc_reduce_session(
        1,
        state[1],
        op,
        failed as u32,
        count.try_into().unwrap(),
        state,
    )
    .unwrap()
}
impl Session {
    fn start_for(corpus: Corpus) -> Result<Self, String> {
        let mut state = [0; 6];
        assert_eq!(step(&mut state, 0, false, 0), 0);
        let child = Browser::start_for(corpus);
        let op = step(&mut state, 1, child.is_err(), 0);
        let child = child?;
        assert_eq!(op, 2);
        Ok(Self {
            child: Some(child),
            state,
        })
    }
    fn capture(&mut self, docs: &[&Node]) -> Result<Vec<Frames>, String> {
        assert_eq!(step(&mut self.state, 2, false, docs.len()), 1);
        let answer = self.child.as_mut().unwrap().capture(docs);
        let op = step(
            &mut self.state,
            3,
            answer.is_err(),
            answer.as_ref().map_or(0, Vec::len),
        );
        let answer = answer?;
        assert_eq!(op, 2);
        Ok(answer)
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        if step(&mut self.state, 4, false, 0) == 3 {
            drop(self.child.take());
            let _ = step(&mut self.state, 5, false, 0);
        }
    }
}
trait Batch {
    fn batch(&mut self, docs: &[&Node]) -> Result<Vec<Result<Frames, String>>, String>;
}
fn capture_batch(
    child: &mut Browser,
    state: &mut [u64; 6],
    docs: &[&Node],
) -> Result<Vec<Result<Frames, String>>, String> {
    assert_eq!(step(state, 2, false, docs.len()), 1);
    let answer = child.capture_candidates(docs);
    let op = step(
        state,
        3,
        answer.is_err(),
        answer.as_ref().map_or(0, Vec::len),
    );
    let answer = answer?;
    assert_eq!(op, 2);
    Ok(answer)
}
impl Batch for Session {
    fn batch(&mut self, docs: &[&Node]) -> Result<Vec<Result<Frames, String>>, String> {
        capture_batch(self.child.as_mut().unwrap(), &mut self.state, docs)
    }
}
// The ignored test lends an already-started Browser for minimization
// and uses it again afterwards. The test owns its lifetime.
#[cfg(test)]
impl Batch for Browser {
    fn batch(&mut self, docs: &[&Node]) -> Result<Vec<Result<Frames, String>>, String> {
        let mut state = [0; 6];
        assert_eq!(step(&mut state, 0, false, 0), 0);
        assert_eq!(step(&mut state, 1, false, 0), 2);
        capture_batch(self, &mut state, docs)
    }
}
