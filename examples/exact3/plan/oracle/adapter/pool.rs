//! Native string adapter. A Rust loan can outlive an ABI call. Keep
//! the last requested output bytes until the next exclusive edit.
#![allow(missing_docs)]
use crate::{
    bytes::{error, session, Reader},
    PlanError,
};
use alloc::{borrow::Cow, boxed::Box, string::String, vec, vec::Vec};
use core::{
    cell::{OnceCell, RefCell},
    fmt,
    sync::atomic::{AtomicU32, Ordering},
};
use plan_k_bindings::{host::Session, plan_bridge_step};

pub struct Strings {
    k: RefCell<Session>,
    namespace: u32,
    pool: Cow<'static, [u8]>,
    output: OnceCell<Vec<u8>>,
}

impl Default for Strings {
    fn default() -> Self {
        // Each generated Session has its own key space. Assign a unique
        // host namespace when exposing a session key outside it.
        static NEXT: AtomicU32 = AtomicU32::new(1);
        let namespace = NEXT
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
            .unwrap();
        Self {
            k: RefCell::new(session()),
            namespace,
            pool: Cow::Borrowed(&[]),
            output: OnceCell::new(),
        }
    }
}

impl Strings {
    #[cfg(test)]
    pub(crate) fn decode(
        r: &mut Reader<'_>,
        whole: &[u8],
        lent: Option<&'static [u8]>,
    ) -> Result<Self, PlanError> {
        Self::open(r, whole, lent, false)
    }
    pub(crate) fn decode_nonempty(
        r: &mut Reader<'_>,
        whole: &[u8],
        lent: Option<&'static [u8]>,
    ) -> Result<Self, PlanError> {
        Self::open(r, whole, lent, true)
    }
    fn open(
        r: &mut Reader<'_>,
        whole: &[u8],
        lent: Option<&'static [u8]>,
        nonempty: bool,
    ) -> Result<Self, PlanError> {
        let mut s = Self {
            pool: Cow::Borrowed(lent.unwrap_or_default()),
            ..Self::default()
        };
        let mut t = [0; 4];
        let ok =
            s.k.get_mut()
                .decode(0, whole, r.pos, lent.is_some(), nonempty, &mut t)
                .unwrap();
        r.pos = t[0] as u32;
        if ok {
            Ok(s)
        } else {
            Err(error(t[1], t[2], t[3]))
        }
    }
    pub fn len(&self) -> usize {
        self.k.borrow_mut().count(0).unwrap() as usize
    }
    pub fn is_empty(&self) -> bool {
        self.k.borrow_mut().none(0).unwrap()
    }
    fn output(&self) -> &[u8] {
        self.output.get_or_init(|| {
            let mut k = self.k.borrow_mut();
            let mut bytes = vec![0; k.byte_count(0).unwrap() as usize];
            assert!(k.publish(0, &mut bytes).unwrap());
            bytes
        })
    }
    pub fn get(&self, id: usize) -> Option<&str> {
        let mut span = [0; 3];
        if !self
            .k
            .borrow_mut()
            .locate(0, id.try_into().ok()?, &mut span)
            .unwrap()
        {
            return None;
        }
        let data = if span[2] != 0 {
            &self.pool[..]
        } else {
            self.output()
        };
        let at = span[0] as usize;
        Some(core::str::from_utf8(&data[at..at + span[1] as usize]).unwrap())
    }
    pub fn iter(&self) -> impl ExactSizeIterator<Item = &str> + DoubleEndedIterator + '_ {
        Cursor(self, [0, self.len() as u32])
    }
    pub fn push(&mut self, s: impl Into<String>) {
        assert!(self.k.get_mut().intern(0, s.into().as_bytes()).unwrap());
        static FIRST: std::sync::Once = std::sync::Once::new();
        FIRST.call_once(|| eprintln!("K adapter called: pool"));
        self.output.take();
    }
    pub fn extend<I: IntoIterator<Item = String>>(&mut self, strings: I) {
        for s in strings {
            self.push(s);
        }
    }
    pub fn set(&mut self, id: usize, s: impl Into<String>) {
        assert!(self
            .k
            .get_mut()
            .replace(0, &self.pool, id.try_into().unwrap(), s.into().as_bytes())
            .unwrap());
        self.output.take();
    }
    pub fn identity(&self) -> usize {
        self.k.borrow_mut().token(0, self.namespace).unwrap() as usize
    }
    fn transfer(&self) -> (Vec<u32>, Vec<u8>) {
        let mut meta = vec![0; 1 + 3 * self.len()];
        let mut k = self.k.borrow_mut();
        let mut bytes = vec![0; k.byte_count(0).unwrap() as usize];
        assert!(k.pack(0, &mut meta, &mut bytes).unwrap());
        (meta, bytes)
    }
}
impl Clone for Strings {
    fn clone(&self) -> Self {
        let (meta, bytes) = self.transfer();
        let mut copy = Self {
            pool: self.pool.clone(),
            ..Self::default()
        };
        assert!(copy
            .k
            .get_mut()
            .unpack(0, &self.pool, &meta, &bytes)
            .unwrap());
        copy
    }
}
impl PartialEq for Strings {
    fn eq(&self, other: &Self) -> bool {
        let (meta, bytes) = other.transfer();
        self.k
            .borrow_mut()
            .equal(0, &self.pool, &other.pool, &meta, &bytes)
            .unwrap()
    }
}
impl fmt::Debug for Strings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut k = self.k.borrow_mut();
        assert!(k.render(0, &self.pool).unwrap());
        let mut dst = vec![0; k.size(0).unwrap() as usize];
        assert!(k.extract(0, &mut dst, true).unwrap());
        f.write_str(core::str::from_utf8(&dst).unwrap())
    }
}
impl core::ops::Index<usize> for Strings {
    type Output = str;
    fn index(&self, id: usize) -> &str {
        self.get(id)
            .unwrap_or_else(|| panic!("string id {id} of {}", self.len()))
    }
}
struct Cursor<'a>(&'a Strings, [u32; 2]);
impl<'a> Cursor<'a> {
    fn step(&mut self, reverse: bool) -> Option<&'a str> {
        let id = plan_bridge_step(&mut self.1, reverse).unwrap();
        self.0.get(id as usize)
    }
}
impl<'a> Iterator for Cursor<'a> {
    type Item = &'a str;
    fn next(&mut self) -> Option<Self::Item> {
        self.step(false)
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = (self.1[1] - self.1[0]) as usize;
        (n, Some(n))
    }
}
impl ExactSizeIterator for Cursor<'_> {}
impl DoubleEndedIterator for Cursor<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.step(true)
    }
}
impl<'a> IntoIterator for &'a Strings {
    type Item = &'a str;
    type IntoIter = Box<dyn Iterator<Item = &'a str> + 'a>;
    fn into_iter(self) -> Self::IntoIter {
        Box::new(self.iter())
    }
}
