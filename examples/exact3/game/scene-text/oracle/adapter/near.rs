use crate::{Seed, Seeds};
use std::cell::Cell;

pub const NEAR_PER_BYTE: u64 = st_k::NEAR_PER_BYTE;

pub(crate) struct Near {
    seeds: Seeds,
    state: Cell<[u64; 6]>,
}

impl Near {
    pub(crate) fn new(bytes: u64, seeds: Seeds) -> Self {
        let mut state = [0; 6];
        let flags = seeds.has(Seed::NearPastTwo) as u64
            | ((seeds.has(Seed::NearUnbounded) as u64) << 1)
            | ((seeds.has(Seed::RowsUnbounded) as u64) << 2);
        assert!(st_k::st_near_init(bytes, flags, &mut state).unwrap());
        Self {
            seeds,
            state: Cell::new(state),
        }
    }
    pub(crate) fn has(&self, seed: Seed) -> bool {
        self.seeds.has(seed)
    }
    fn account(&self, op: u32, n: u64) -> u64 {
        let mut state = self.state.get();
        let result = st_k::st_account(&mut state, op, n).unwrap();
        self.state.set(state);
        result
    }
    pub(crate) fn probe(&self, n: u64) {
        self.account(0, n);
    }
    pub(crate) fn probes(&self) -> u64 {
        self.account(0, 0)
    }
    pub(crate) fn hold(&self, n: u64) -> bool {
        self.account(1, n) != 0
    }
    pub(crate) fn release(&self, n: u64) -> u64 {
        self.account(2, n)
    }
    pub(crate) fn spent(&self) -> u64 {
        self.account(3, 0)
    }
}

pub(crate) fn nearest<'a>(
    word: &str,
    candidates: impl IntoIterator<Item = &'a str>,
    near: &Near,
) -> Option<String> {
    near.account(4, 0);
    let mut best: Option<&str> = None;
    for c in candidates {
        let mut state = near.state.get();
        let action = st_k::st_candidate(
            &mut state,
            word.as_bytes(),
            c.as_bytes(),
            best.unwrap_or_default().as_bytes(),
        )
        .unwrap();
        near.state.set(state);
        match action {
            0 => {}
            1 => best = Some(c),
            2 => return None,
            _ => panic!("invalid candidate or allocation failure"),
        }
    }
    best.map(String::from)
}

pub(crate) fn some_of(items: impl Iterator<Item = String>, total: usize) -> String {
    let mut names = Vec::new();
    let mut ends = Vec::new();
    for name in items.take(st_k::st_offer_limit().unwrap() as usize) {
        names.extend(name.as_bytes());
        ends.push(u32::try_from(names.len()).unwrap());
    }
    let mut buf = vec![0; names.len() + 80];
    let n = st_k::st_some_of(&names, &ends, total as u64, &mut buf).unwrap();
    buf.truncate(usize::try_from(n).unwrap());
    String::from_utf8(buf).unwrap()
}
