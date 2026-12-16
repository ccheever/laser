// Typed views for the tests that inspect or clear private state.
use crate::ffi::*;
use exact_model::{State, Verdict};

pub(crate) struct Posts(pub Vec<u64>);
impl Posts {
    pub fn new() -> Self {
        Self(vec![0; 6])
    }
    pub fn len(&self) -> usize {
        self.0[0] as usize
    }
    pub fn clear(&mut self) {
        assert!(ee_queue(&mut self.0, 0, 0, 0, 0).unwrap())
    }
    pub fn push_back(&mut self, (o, a, r): (u64, u16, bool)) {
        if self.len() == (self.0.len() - 3) / 3 {
            let mut next = vec![0; 3 + 6 * self.len()];
            assert!(ee_grow_queue(&self.0, &mut next).unwrap());
            self.0 = next;
        }
        assert!(ee_queue(&mut self.0, 1, o, a as _, r as _).unwrap())
    }
    pub fn pop_front(&mut self) {
        assert!(ee_queue(&mut self.0, 2, 0, 0, 0).unwrap())
    }
    pub fn iter(&self) -> impl Iterator<Item = (u64, u16)> + '_ {
        let cap = (self.0.len() - 3) / 3;
        (0..self.len()).map(move |i| {
            let p = 3 + 3 * ((i + self.0[2] as usize) % cap);
            (self.0[p], self.0[p + 1] as u16)
        })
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

// The provider owns opaque, potentially non-Copy Rust capabilities.
// K owns slot assignment, reuse, FIFO links, lookup and session labels.
pub(crate) struct Pending<T> {
    links: Vec<u32>,
    slots: Vec<Option<T>>,
}
impl<T> Pending<T> {
    pub fn new() -> Self {
        Self {
            links: vec![0; 5],
            slots: vec![],
        }
    }
    pub fn len(&self) -> usize {
        self.links[4] as usize
    }
    pub fn clear(&mut self) {
        assert_eq!(ee_pending(&mut self.links, 0).unwrap(), 1);
        self.slots.clear();
    }
    pub fn extend(&mut self, items: impl IntoIterator<Item = T>) {
        for item in items {
            let mut slot = ee_pending(&mut self.links, 1).unwrap();
            if slot == 0 {
                self.links.resize(self.links.len() * 2, 0);
                slot = ee_pending(&mut self.links, 1).unwrap();
            }
            let index = slot.checked_sub(1).unwrap() as usize;
            if index == self.slots.len() {
                self.slots.push(None)
            }
            assert!(self.slots[index].replace(item).is_none());
        }
    }
    pub fn pop_front(&mut self) -> Option<T> {
        let index = ee_pending(&mut self.links, 2).unwrap().checked_sub(1)?;
        self.slots[index as usize].take()
    }
}

pub(crate) struct Bindings<T> {
    directory: Vec<u64>,
    sessions: Vec<u64>,
    slots: Vec<T>,
}
impl<T> Bindings<T> {
    pub fn new() -> Self {
        Self {
            directory: vec![0],
            sessions: vec![],
            slots: vec![],
        }
    }
    pub fn end(&mut self, policy: crate::HostPolicy) {
        if ee_end(&mut self.directory, policy as _).unwrap() {
            self.slots.clear();
        }
    }
    pub fn get(&self, key: &u64) -> Option<(u64, &T)> {
        let i = ee_capability(&self.directory, *key)
            .unwrap()
            .checked_sub(1)? as usize;
        Some((self.sessions[i], &self.slots[i]))
    }
    #[cfg(test)]
    pub fn contains_key(&self, key: &u64) -> bool {
        self.get(key).is_some()
    }
    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.directory[0] == 0
    }
    pub fn insert(&mut self, key: u64, (session, work): (u64, T)) {
        let n = self.slots.len() + 1;
        self.directory.resize(1 + 2 * n, 0);
        self.sessions.resize(n, 0);
        let i = ee_bind(&mut self.directory, &mut self.sessions, key, session)
            .unwrap()
            .checked_sub(1)
            .unwrap() as usize;
        if i == self.slots.len() {
            self.slots.push(work)
        } else {
            self.slots[i] = work
        }
    }
}

#[derive(Default, Debug)]
pub(crate) struct Senders(pub [u64; 3]);
impl Senders {
    pub fn ids(&self) -> &[u64] {
        &self.0[1..][..self.0[0] as usize]
    }
}
#[cfg(test)]
impl PartialEq<[u64; 2]> for Senders {
    fn eq(&self, other: &[u64; 2]) -> bool {
        self.ids() == other
    }
}

pub(crate) struct History(pub Vec<u64>);
impl Default for History {
    fn default() -> Self {
        Self(vec![0; 9])
    }
}
impl History {
    pub fn push(&mut self, record: exact_model::Record) {
        if self.0[0] as usize == (self.0.len() - 1) / 2 {
            self.0.resize(self.0.len() * 2 - 1, 0)
        }
        assert!(ee_commit(&mut self.0, record.index, record.verdict as _).unwrap())
    }
}
pub(crate) fn problem(missing: &[u64]) -> String {
    let mut dst = vec![0; 64 + 22 * missing.len()];
    let len = ee_problem(missing, &mut dst).unwrap();
    dst.truncate(len as usize);
    String::from_utf8(dst).unwrap()
}
