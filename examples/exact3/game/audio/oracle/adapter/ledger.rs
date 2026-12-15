use crate::{k, rows, Fault};
use exact_game_core::CueKey;
pub const LEDGER: usize = 4096;
#[derive(Clone, Debug)]
pub struct Ledger {
    state: [u64; 4],
    rows: Vec<u64>,
    view: Vec<CueKey>,
    snapshot: Vec<u64>,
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
        let mut state = [0; 4];
        let words = k::ga_ledger_init(&mut state, seed).unwrap();
        Self {
            state,
            rows: vec![0; words as usize],
            view: Vec::with_capacity(LEDGER),
            snapshot: vec![0; words as usize],
        }
    }
    pub fn clear(&mut self) {
        k::ga_ledger_clear(&mut self.state).unwrap();
        self.view.clear();
    }
    pub fn beyond(&self) -> u64 {
        k::ga_ledger_beyond(&self.state).unwrap()
    }
    pub fn words(&mut self) -> &[u64] {
        let n = k::ga_ledger_snapshot(&mut self.state, &self.rows, &mut self.snapshot).unwrap();
        &self.snapshot[..n as usize]
    }
    pub fn keys(&self) -> &[CueKey] {
        let n = k::ga_keys_extent(&self.state, self.view.len() as u64).unwrap();
        assert_ne!(n, u32::MAX);
        &self.view[..n as usize]
    }
    pub fn push(&mut self, key: CueKey) {
        let w = [
            key.tick.0,
            key.kind,
            key.source.is_some() as _,
            key.source.map_or(0, rows::pack),
            key.n as _,
        ];
        let mut patch = [0; 7];
        match k::ga_ledger_apply(&mut self.state, &mut self.rows, &w, &mut patch).unwrap() {
            0 => (),
            1 => {
                self.view.truncate(patch[0] as usize);
                let [_, _, tick, kind, present, source, n] = patch;
                self.view.insert(
                    patch[1] as usize,
                    CueKey {
                        tick: exact_game_core::Tick(tick),
                        kind,
                        source: (present != 0).then(|| rows::entity(source)),
                        n: n as _,
                    },
                );
            }
            _ => unreachable!("ledger backing is too small"),
        }
    }
}
impl PartialEq for Ledger {
    fn eq(&self, other: &Self) -> bool {
        k::ga_ledger_equal(
            &self.state,
            &other.state,
            &self.rows,
            &other.rows,
            &self.snapshot[..self.state[3] as usize],
            &other.snapshot[..other.state[3] as usize],
        )
        .unwrap()
    }
}
impl Eq for Ledger {}
