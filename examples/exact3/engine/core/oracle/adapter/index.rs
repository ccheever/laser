// Keep the original Rust interface, including the borrowed usize. A
// mutable borrow finishes before the next call on this root. K has
// already made its bucket exclusive and remembers the exact entry.
use alloc::rc::Rc;
use core::cell::{Cell, RefCell, RefMut};
use core_k::index::host::Session as IndexSession;

struct IndexRoot {
    forest: Rc<RefCell<IndexSession>>,
    id: u32,
}

#[cfg(test)]
struct FirstEntry {
    value: usize,
}

#[cfg(test)]
impl IndexRoot {
    // The original negative control deliberately ignores all but the
    // first entry in a bucket. Project that one field for the test.
    fn get(&self, hash: u64) -> Option<[FirstEntry; 1]> {
        let mut word = [0];
        self.forest
            .borrow_mut()
            .first(0, self.id, hash, &mut word)
            .unwrap()
            .then(|| {
                [FirstEntry {
                    value: word[0] as usize,
                }]
            })
    }
}

pub struct KeyedIndex {
    buckets: IndexRoot,
    #[cfg(test)]
    forced_hash: Option<u64>,
    borrowed: usize,
    pending: Cell<bool>,
}

impl KeyedIndex {
    fn bind(forest: Rc<RefCell<IndexSession>>, id: u32) -> Self {
        assert_ne!(id, 0, "K index allocation refused");
        Self {
            buckets: IndexRoot { forest, id },
            #[cfg(test)]
            forced_hash: None,
            borrowed: 0,
            pending: Cell::new(false),
        }
    }

    pub fn new(session_seed: u64) -> Self {
        let mut session = IndexSession::new(1).unwrap();
        session.create(0).unwrap();
        let id = session
            .open(0, session_seed, cfg!(debug_assertions))
            .unwrap();
        Self::bind(Rc::new(RefCell::new(session)), id)
    }

    fn ready(&self) -> RefMut<'_, IndexSession> {
        let mut session = self.buckets.forest.borrow_mut();
        let id = self.buckets.id;
        if self.pending.get() {
            assert!(session.publish(0, id, self.borrowed as u64).unwrap());
            self.pending.set(false);
        }
        #[cfg(test)]
        assert!(session
            .force(
                0,
                id,
                self.forced_hash.is_some(),
                self.forced_hash.unwrap_or(0),
            )
            .unwrap());
        session
    }

    pub fn operations(&self) -> u64 {
        self.ready().operations(0, self.buckets.id).unwrap()
    }

    #[cfg(test)]
    fn hash(&self, key: &[u8]) -> u64 {
        self.ready().hash_key(0, self.buckets.id, key).unwrap()
    }

    pub fn lookup(&self, key: &[u8]) -> Option<usize> {
        let mut dst = [0];
        self.ready()
            .lookup(0, self.buckets.id, key, &mut dst)
            .unwrap()
            .then_some(dst[0] as usize)
    }

    pub fn insert(&mut self, key: &[u8], value: usize) -> Result<(), CoreFault> {
        wire_status(
            self.ready()
                .insert(0, self.buckets.id, key, value as u64)
                .unwrap(),
        )
    }

    fn edit_key(&self, key: &[u8], erase: bool) -> Option<usize> {
        let mut dst = [0];
        match self
            .ready()
            .edit_key(0, self.buckets.id, key, erase, &mut dst)
            .unwrap()
        {
            0 => None,
            1 => Some(dst[0] as usize),
            code => panic!("infallible index edit refused with {code}"),
        }
    }

    pub fn erase(&mut self, key: &[u8]) -> Option<usize> {
        self.edit_key(key, true)
    }

    pub(crate) fn value_mut(&mut self, key: &[u8]) -> Option<&mut usize> {
        self.borrowed = self.edit_key(key, false)?;
        self.pending.set(true);
        Some(&mut self.borrowed)
    }
}

impl Clone for KeyedIndex {
    fn clone(&self) -> Self {
        let id = self.ready().snapshot(0, self.buckets.id).unwrap();
        let copy = Self::bind(self.buckets.forest.clone(), id);
        #[cfg(test)]
        let copy = {
            let mut copy = copy;
            copy.forced_hash = self.forced_hash;
            copy
        };
        copy
    }
}

impl Drop for KeyedIndex {
    fn drop(&mut self) {
        assert!(self.ready().release(0, self.buckets.id).unwrap());
    }
}
