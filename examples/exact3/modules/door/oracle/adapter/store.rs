use crate::native;
use std::cell::RefCell;

pub(crate) struct Store {
    session: RefCell<native::host::Session>,
}

impl Default for Store {
    fn default() -> Self {
        let mut session = native::host::Session::new(1).unwrap();
        session.create(0).unwrap();
        Self {
            session: RefCell::new(session),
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
        id
    }
    pub fn text(&self, id: u64) -> String {
        let mut session = self.session.borrow_mut();
        let size = session.spelling(0, id, &mut []).unwrap();
        let mut dst = vec![0; size as usize];
        assert_eq!(session.spelling(0, id, &mut dst).unwrap(), size);
        String::from_utf8(dst).unwrap()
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

impl Store {
    pub fn save(&self, b: &[u8]) -> u64 {
        self.session.borrow_mut().save(0, b).unwrap()
    }
    pub fn load(&self, id: u64) -> Vec<u8> {
        let mut session = self.session.borrow_mut();
        let size = session.load(0, id, &mut []).unwrap();
        let mut dst = vec![0; size as usize];
        assert_eq!(session.load(0, id, &mut dst).unwrap(), size);
        dst
    }
}
pub fn reason(code: u64, n: u64, m: u64, a: &str, b: &str, c: &str) -> String {
    let mut dst = vec![0; 360 + a.len() + b.len() + c.len()];
    let count = native::door_reason(
        code.try_into().unwrap(),
        n,
        m,
        a.as_bytes(),
        b.as_bytes(),
        c.as_bytes(),
        &mut dst,
    )
    .unwrap();
    assert_ne!(count, u32::MAX);
    dst.truncate(count as usize);
    String::from_utf8(dst).unwrap()
}

pub fn debug_string(s: &str) -> String {
    let mut dst = vec![0; 10 * s.len() + 2];
    let n = crate::dependency::door_debug(s.as_bytes(), &mut dst).unwrap();
    assert_ne!(n, u32::MAX);
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}

impl Clone for Store {
    fn clone(&self) -> Self {
        let copy = Self::default();
        let mut src = self.session.borrow_mut();
        let mut words = [0; 9];
        for part in 0..3 {
            for p in 0..u32::MAX {
                let n = src.chunk(0, part, p, &mut words).unwrap();
                if n == 0 {
                    break;
                }
                assert!(copy
                    .session
                    .borrow_mut()
                    .append_chunk(0, part, &words[..n as usize])
                    .unwrap());
            }
        }
        copy
    }
}
impl std::fmt::Debug for Store {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DoorStore").finish_non_exhaustive()
    }
}

pub fn joined(parts: impl Iterator<Item = String>) -> String {
    parts
        .reduce(|a, b| reason(55, 0, 0, &a, &b, ""))
        .unwrap_or_default()
}
