use crate::{k, Fault};
use exact_game_core::CueKey;
pub const LEDGER: usize = 4096;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ledger {
    state: [u64; 3],
    rows: Vec<u64>,
    view: Vec<CueKey>,
}
impl Default for Ledger {
    fn default() -> Self {
        Self::new()
    }
}
impl Ledger {
    pub fn new() -> Self {
        Self::make(0)
    }
    #[cfg(debug_assertions)]
    pub fn seeded(seed: Fault) -> Self {
        Self::make(seed as u32 + 1)
    }
    fn make(seed: u32) -> Self {
        let mut state = [0; 3];
        let words = k::ga_ledger_init(&mut state, seed).unwrap();
        Self {
            state,
            rows: vec![0; words as usize],
            view: Vec::with_capacity(LEDGER),
        }
    }
    pub fn clear(&mut self) {
        k::ga_ledger_clear(&mut self.state).unwrap();
        self.view.clear();
    }
    pub fn beyond(&self) -> u64 {
        self.state[1]
    }
    pub fn words(&mut self) -> &[u64] {
        &self.rows[..self.state[0] as usize * 5]
    }
    pub fn keys(&self) -> &[CueKey] {
        &self.view
    }
    pub fn push(&mut self, mut key: CueKey) {
        let packed = key
            .source
            .map_or(0, |e| (e.index as u64) << 32 | e.generation as u64);
        let at = k::ga_ledger_push(
            &mut self.state,
            &mut self.rows,
            key.tick.0,
            key.kind,
            key.source.is_some() as u64,
            packed,
            key.n as u64,
        )
        .unwrap() as usize;
        if at < self.state[0] as usize {
            if self.rows[at * 5 + 2] == 0 {
                key.source = None
            }
            self.view.truncate(self.state[0] as usize - 1);
            self.view.insert(at, key);
        }
    }
}
