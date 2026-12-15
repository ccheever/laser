// Typed views for the tests that inspect or clear private state.
use crate::ffi::*;
use exact_model::{State, Verdict};

pub(crate) struct Posts(pub Vec<u64>);
impl Posts {
    pub fn new() -> Self {
        Self(vec![0; 2])
    }
    pub fn len(&self) -> usize {
        self.0[0] as usize
    }
    pub fn clear(&mut self) {
        assert!(ee_queue(&mut self.0, 0, 0, 0, 0).unwrap())
    }
    pub fn push_back(&mut self, (o, a, r): (u64, u16, bool)) {
        self.0.resize(5 + self.len() * 3, 0);
        assert!(ee_queue(&mut self.0, 1, o, a as _, r as _).unwrap())
    }
    pub fn pop_front(&mut self) {
        assert!(ee_queue(&mut self.0, 2, 0, 0, 0).unwrap())
    }
    pub fn iter(&self) -> impl Iterator<Item = (u64, u16)> + '_ {
        self.0[2..]
            .chunks_exact(3)
            .take(self.len())
            .map(|r| (r[0], r[1] as u16))
    }
}

#[derive(Default)]
pub(crate) struct Settled(Vec<u64>);
impl Settled {
    pub fn clear(&mut self) {
        self.0.clear()
    }
    pub fn insert(&mut self, key: u64) {
        let count = self.0.len() / 2;
        self.0.resize(count * 2 + 2, 0);
        let n = ee_store(&mut self.0, count.try_into().unwrap(), key, 1).unwrap();
        self.0.truncate(n as usize * 2)
    }
    pub fn extend(&mut self, keys: impl IntoIterator<Item = u64>) {
        for key in keys {
            self.insert(key)
        }
    }
    pub fn contains(&self, key: &u64) -> bool {
        let n = ee_locate(&self.0, (self.0.len() / 2).try_into().unwrap(), *key).unwrap();
        self.0.get(2 * n as usize) == Some(key)
    }
    #[cfg(test)]
    pub fn iter(&self) -> impl Iterator<Item = &u64> {
        self.0.iter().step_by(2)
    }
}

pub(crate) fn turn(state: &mut State, writes: &[(u16, i64)], v: Verdict, revision: &mut u64) {
    let old = crate::slots(state);
    let pairs: Vec<_> = writes
        .iter()
        .flat_map(|&(k, v)| [k as u64, v as u64])
        .collect();
    let mut fresh = vec![0; old.len() + pairs.len()];
    let n = ee_turn(&old, &pairs, v as _, &mut fresh).unwrap();
    fresh.truncate(n as usize);
    *revision = ee_revision(*revision, 0, &old, &fresh).unwrap();
    *state = fresh
        .chunks_exact(2)
        .map(|r| (r[0] as u16, r[1] as i64))
        .collect()
}
