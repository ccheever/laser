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
    pub fn name(&self, s: &str) -> u64 {
        let id = self.session.borrow_mut().name(0, s.as_bytes()).unwrap();
        assert_ne!(id, 0);
        id
    }
    pub fn temporary(&self, s: &str) -> u64 {
        let id = self
            .session
            .borrow_mut()
            .temporary(0, s.as_bytes())
            .unwrap();
        assert_ne!(id, 0);
        id
    }
    pub fn text(&self, id: u64) -> String {
        let mut session = self.session.borrow_mut();
        let size = session.spelling(0, id, &mut []).unwrap();
        let mut dst = vec![0; usize::try_from(size).unwrap()];
        assert_eq!(session.spelling(0, id, &mut dst).unwrap(), size);
        String::from_utf8(dst).unwrap()
    }
    pub fn validation_path(&self, status: u64) -> String {
        let mut session = self.session.borrow_mut();
        let size = session.validation_path(0, status, &mut []).unwrap();
        let mut dst = vec![0; usize::try_from(size).unwrap()];
        assert_eq!(session.validation_path(0, status, &mut dst).unwrap(), size);
        String::from_utf8(dst).unwrap()
    }
    pub fn get(&self, i: u64, col: u64) -> u64 {
        self.call(0, &[i, col])
    }
    pub fn answer(&self, col: u64) -> u64 {
        self.get(0, col)
    }
    pub fn releases(&self, start: u64, ids: &mut [u64]) {
        let n = self
            .session
            .borrow_mut()
            .yield_releases(0, start, ids)
            .unwrap();
        assert_eq!(n as usize, ids.len());
    }
    pub fn count(&self, t: u64) -> usize {
        usize::try_from(self.call(1, &[t])).unwrap()
    }
    pub fn nth(&self, t: u64, n: usize) -> u64 {
        self.call(2, &[t, n as u64])
    }
    pub fn first(&self, t: u64, key: u64) -> u64 {
        self.call(4, &[t, key])
    }
    pub fn rows(&self, t: u64) -> impl Iterator<Item = u64> + '_ {
        self.after(t, 0)
    }
    pub fn after(&self, tag: u64, parent: u64) -> impl Iterator<Item = u64> + '_ {
        self.members(tag, parent, parent)
    }
    pub fn members(&self, tag: u64, parent: u64, start: u64) -> impl Iterator<Item = u64> + '_ {
        let mut cursor = start;
        std::iter::from_fn(move || {
            cursor = self.call(7, &[tag, cursor, parent]);
            (cursor != 0).then_some(cursor)
        })
    }
}

impl Store {
    pub fn transfer(&self, dst: &Store, leases: bool) {
        dst.call(if leases { 116 } else { 57 }, &[]);
        let mut cursor = 0;
        let mut words = [0; 12];
        loop {
            cursor = self
                .session
                .borrow_mut()
                .xfer(0, leases, cursor, &mut words)
                .unwrap();
            if cursor == 0 {
                break;
            }
            for id in &mut words[10..] {
                if *id != 0 {
                    *id = dst.name(&self.text(*id));
                }
            }
            dst.call(139, &words);
        }
    }
    pub fn upload(&self, data: &[u8]) {
        assert!(self.session.borrow_mut().upload(0, data).unwrap());
    }
    pub fn save(&self, b: &[u8]) -> u64 {
        let id = self.session.borrow_mut().save(0, b).unwrap();
        assert_ne!(id, u64::from(u32::MAX), "K packet capacity exhausted");
        id
    }
    pub fn load(&self, id: u64) -> Vec<u8> {
        let mut session = self.session.borrow_mut();
        let size = session.load(0, id, &mut []).unwrap();
        let mut dst = vec![0; usize::try_from(size).unwrap()];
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
    dst.truncate(usize::try_from(count).unwrap());
    String::from_utf8(dst).unwrap()
}

pub fn debug_string(s: &str) -> String {
    let mut dst = vec![0; 10 * s.len() + 2];
    let n = crate::dependency::door_debug(s.as_bytes(), &mut dst).unwrap();
    assert_ne!(n, u32::MAX);
    dst.truncate(usize::try_from(n).unwrap());
    String::from_utf8(dst).unwrap()
}

impl Clone for Store {
    fn clone(&self) -> Self {
        let copy = Self::default();
        let mut src = self.session.borrow_mut();
        let mut words = [0; 9];
        for part in 0..4 {
            for p in 0..u32::MAX {
                let n = src.chunk(0, part, p, &mut words).unwrap();
                if n == 0 {
                    break;
                }
                assert!(copy
                    .session
                    .borrow_mut()
                    .append_chunk(0, part, &words[..usize::try_from(n).unwrap()])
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

// Only reference-returning Rust APIs require a stable address. The
// key, row and ordinal all come from K. A write discards the borrowed
// projections, which are never used as inputs to a state transition.
#[derive(Clone, Debug)]
pub(crate) struct Borrowed<T>(std::cell::OnceCell<Vec<std::cell::OnceCell<T>>>);
impl<T> Default for Borrowed<T> {
    fn default() -> Self {
        Self(Default::default())
    }
}
impl<T> Borrowed<T> {
    pub fn reset(&mut self) {
        self.0.take();
    }
    pub fn validation_path(&self, status: u64) -> String {
        let mut session = self.session.borrow_mut();
        let size = session.validation_path(0, status, &mut []).unwrap();
        let mut dst = vec![0; usize::try_from(size).unwrap()];
        assert_eq!(session.validation_path(0, status, &mut dst).unwrap(), size);
        String::from_utf8(dst).unwrap()
    }
    pub fn get(&self, k: &Store, tag: u64, key: u64, read: impl FnOnce(u64) -> T) -> Option<&T> {
        let rank = k.call(137, &[tag, key]).checked_sub(1)?;
        let p = k.answer(0);
        let slots = self.0.get_or_init(|| {
            (0..k.count(tag))
                .map(|_| std::cell::OnceCell::new())
                .collect()
        });
        Some(slots[usize::try_from(rank).unwrap()].get_or_init(|| read(p)))
    }
}
