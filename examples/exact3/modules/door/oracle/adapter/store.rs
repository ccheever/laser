use crate::{native, BTreeMap};
use std::cell::RefCell;

pub(crate) struct Store {
    session: RefCell<native::host::Session>,
    strings: RefCell<BTreeMap<u64, String>>,
}

impl Default for Store {
    fn default() -> Self {
        let mut session = native::host::Session::new(1).unwrap();
        session.create(0).unwrap();
        Self {
            session: RefCell::new(session),
            strings: RefCell::default(),
        }
    }
}
impl Store {
    pub fn call(&self, op: u32, args: &[u64]) -> u64 {
        let mut msg = [0; 12];
        msg[..args.len()].copy_from_slice(args);
        self.session.borrow_mut().step(0, op, &msg).unwrap()
    }
    pub fn edge(&self, operation: u64, key: u64) {
        self.session.borrow_mut().edge(0, operation, key).unwrap();
    }
    pub fn name(&self, s: &str) -> u64 {
        let id = self.session.borrow_mut().name(0, s.as_bytes()).unwrap();
        assert_ne!(id, 0);
        self.strings
            .borrow_mut()
            .entry(id)
            .or_insert_with(|| s.into());
        id
    }
    pub fn text(&self, id: u64) -> String {
        self.strings.borrow()[&id].clone()
    }
    pub fn get(&self, i: u64, col: u64) -> u64 {
        self.call(0, &[i, col])
    }
    pub fn answer(&self, col: u64) -> u64 {
        self.get(0, col)
    }
    pub fn count(&self, t: u64) -> usize {
        self.call(1, &[t]) as usize
    }
    pub fn nth(&self, t: u64, n: usize) -> u64 {
        self.call(2, &[t, n as u64])
    }
    pub fn first(&self, t: u64, key: u64) -> u64 {
        self.call(4, &[t, key])
    }
    pub fn rows(&self, t: u64) -> impl Iterator<Item = u64> + '_ {
        (0..self.count(t)).map(move |i| self.nth(t, i))
    }
}
