// Typed backing for opaque Copy keys, comparison replies, and Work reporting.
// No links, search policy, hashes or page lifetimes live here.
use crate::page_cells::{encode, Column};
use crate::pages_abi::*;
use exact_game_store::{Count, Work};
use std::{cell::RefCell, rc::Rc};

type Path = [u32; 40];
pub(crate) struct Index<K: Copy + Ord + 'static> {
    pool: Rc<RefCell<Vec<u64>>>,
    root: u64,
    keys: crate::page_loans::Loans<Rc<Column<K>>>,
    pub work: Work,
}

impl<K: Copy + Ord + 'static> Drop for Index<K> {
    fn drop(&mut self) {
        assert!(gc_pages_release(&mut self.pool.borrow_mut(), self.root).unwrap());
    }
}

fn extend(pool: &mut Vec<u64>, pages: u32) {
    let n = gc_pages_capacity(pool.len().try_into().unwrap(), pages).unwrap();
    assert_ne!(n, 0);
    pool.resize(n as usize, 0);
}
impl<K: Copy + Ord + 'static> Clone for Index<K> {
    fn clone(&self) -> Self {
        let mut pool = self.pool.borrow_mut();
        let mut root = gc_paged_map_clone(&mut pool, self.root).unwrap();
        if root == 0 {
            extend(&mut pool, 1);
            root = gc_paged_map_clone(&mut pool, self.root).unwrap();
        }
        assert_ne!(root, 0);
        Self {
            pool: self.pool.clone(),
            root,
            keys: self.keys.clone(),
            work: self.work.clone(),
        }
    }
}

impl<K: Copy + Ord + 'static> Index<K> {
    pub fn new() -> Self {
        let mut pool = vec![];
        extend(&mut pool, 2);
        let root = gc_paged_map_new(&mut pool).unwrap();
        assert_ne!(root, 0);
        Self {
            pool: Rc::new(RefCell::new(pool)),
            root,
            keys: Default::default(),
            work: Work::default(),
        }
    }
    fn locate(&self, id: u64) -> (&Column<K>, u32) {
        let pos = gc_pages_key_position(id.try_into().unwrap()).unwrap();
        (self.keys.get(pos.block).unwrap(), pos.row)
    }
    fn key(&self, id: u64) -> &K {
        let (keys, row) = self.locate(id);
        keys.get(row).unwrap()
    }
    pub fn len(&self) -> usize {
        gc_paged_map_len(&self.pool.borrow(), self.root).unwrap() as usize
    }
    pub fn depth(&self) -> usize {
        gc_paged_map_depth(&self.pool.borrow(), self.root).unwrap() as usize
    }
    pub fn first_key(&self) -> Option<&K> {
        let r = gc_paged_map_first_key(&self.pool.borrow(), self.root).unwrap();
        (r.kind == 1).then(|| self.key(r.key))
    }
    fn seek(&self, path: &mut Path, key: Option<&K>, mode: u32) -> GcPagesRead {
        let mut answer = 0;
        loop {
            let r = gc_pages_seek(&self.pool.borrow(), self.root, path, mode, answer).unwrap();
            self.work.add(Count::PagedSpine, r.visits as u64);
            if r.kind != 2 {
                assert_ne!(r.kind, 3);
                return r;
            }
            let target = key.unwrap();
            let (keys, row) = self.locate(r.key);
            answer = gc_pages_key_compare(keys.rows[row as usize], encode(*target)).unwrap();
            if answer != 0 {
                continue;
            }
            let stored = keys.get(row).unwrap();
            let order = if r.slot == 1 {
                target.cmp(stored).reverse()
            } else {
                stored.cmp(target)
            };
            answer = (order as i32 + 2) as u32;
        }
    }
    pub fn get(&self, key: &K) -> Option<(&K, u32)> {
        let r = self.seek(&mut [0; 40], Some(key), 0);
        (r.kind == 1).then(|| (self.key(r.key), r.slot))
    }
    fn edit(&mut self, key: Option<K>, op: u32, slot: u32) -> Option<(K, u32)> {
        let mut path = [0; 40];
        self.seek(&mut path, key.as_ref(), if key.is_none() { 5 } else { 1 });
        let mut pool = self.pool.borrow_mut();
        let id = gc_pages_ticket(&pool, self.root).unwrap();
        let r = loop {
            let r = gc_pages_commit(&mut pool, self.root, &path, op, id as u64, slot).unwrap();
            if r.status != 2 {
                break r;
            }
            extend(&mut pool, r.need);
        };
        assert!(r.status <= 1);
        let old = (r.status == 1).then(|| (*self.key(r.key), r.slot));
        self.work.add(Count::PagesCopied, r.copies as u64);
        self.work.add(Count::RowsWritten, r.written as u64);
        let binding = gc_pages_binding(&r, op, id).unwrap();
        if binding.action != 0 {
            let pos = gc_pages_key_position(binding.id).unwrap();
            let page = self
                .keys
                .at(pos.block)
                .get_or_insert_with(|| Rc::new(Column::new(pos.width as usize)));
            let column = Rc::make_mut(page);
            let i = pos.row as usize;
            let cell = gc_pages_rebind(
                &mut pool,
                self.root,
                binding,
                column.rows[i],
                key.map(encode).unwrap_or_default(),
            )
            .unwrap();
            assert_ne!(cell.tag, 5);
            column.rows[i] = cell;
            if !column.opaque.is_empty() {
                column.opaque[i] = key.filter(|_| cell.tag == 4);
            }
        }
        old
    }
    pub fn insert_if_absent(&mut self, k: K, slot: u32) -> Option<u32> {
        self.edit(Some(k), 0, slot).map(|p| p.1)
    }
    pub fn remove_entry(&mut self, k: &K) -> Option<(K, u32)> {
        self.edit(Some(*k), 1, 0)
    }
    pub fn update_slot(&mut self, k: &K, slot: u32) {
        self.edit(Some(*k), 2, slot).unwrap();
    }
    pub fn pop_first(&mut self) -> Option<(K, u32)> {
        self.edit(None, 1, 0)
    }
    pub fn range(&self, key: Option<&K>, reseek: bool) -> Range<'_, K> {
        let mut path = [0; 40];
        self.seek(&mut path, key, if key.is_none() { 2 } else { 3 });
        Range {
            owner: self,
            path,
            reseek,
        }
    }
    pub fn digest(&self, cached: bool, row: &mut dyn FnMut(&K) -> u64) -> u64 {
        let mut stack = [0; 52];
        let mut reply = None;
        loop {
            let r = gc_pages_hash(
                &mut self.pool.borrow_mut(),
                self.root,
                &mut stack,
                cached,
                reply.is_some(),
                reply.unwrap_or(0),
            )
            .unwrap();
            self.work.add(Count::PagedHashes, r.visits as u64);
            if r.kind == 0 {
                return r.key;
            }
            assert_eq!(r.kind, 1);
            reply = Some(row(self.key(r.key)));
        }
    }
    pub fn changes(&self, before: &Self, skip: bool, f: &mut dyn FnMut(Option<K>, Option<K>)) {
        let shared = skip && Rc::ptr_eq(&self.pool, &before.pool);
        if gc_pages_same(
            &self.pool.borrow(),
            &before.pool.borrow(),
            self.root,
            before.root,
            shared,
        )
        .unwrap()
        {
            return;
        }
        let (mut a, mut b) = (self.range(None, false), before.range(None, false));
        let mut order = 0;
        loop {
            let action = gc_pages_merge(
                &self.pool.borrow(),
                &before.pool.borrow(),
                &a.path,
                &b.path,
                shared,
                order,
            )
            .unwrap();
            order = 0;
            match action {
                0 => return,
                4 => {
                    a.step(2);
                    b.step(2);
                }
                5 => {
                    let (x, y) = (a.head(), b.head());
                    order = gc_pages_key_compare(encode(*x), encode(*y)).unwrap();
                    if order == 0 {
                        order = (x.cmp(y) as i32 + 2) as u32;
                    }
                }
                _ => {
                    let left = if action & 1 != 0 {
                        a.step(1).map(|p| *p.0)
                    } else {
                        None
                    };
                    let right = if action & 2 != 0 {
                        b.step(1).map(|p| *p.0)
                    } else {
                        None
                    };
                    if left.is_some() || right.is_some() {
                        f(left, right);
                    }
                }
            }
        }
    }
}
pub(crate) struct Range<'a, K: Copy + Ord + 'static> {
    owner: &'a Index<K>,
    path: Path,
    reseek: bool,
}
impl<'a, K: Copy + Ord + 'static> Range<'a, K> {
    fn head(&self) -> &K {
        let r = gc_pages_head(&self.owner.pool.borrow(), &self.path).unwrap();
        self.owner.key(r.key)
    }
    fn step(&mut self, action: u32) -> Option<(&'a K, u32)> {
        let r = gc_pages_step(
            &self.owner.pool.borrow(),
            &mut self.path,
            action,
            self.reseek,
        )
        .unwrap();
        self.owner.work.add(Count::PagedSpine, r.visits as u64);
        if r.kind == 5 {
            self.owner
                .seek(&mut self.path, Some(self.owner.key(r.key)), 4);
        }
        matches!(r.kind, 1 | 5).then(|| (self.owner.key(r.key), r.slot))
    }
}
impl<'a, K: Copy + Ord + 'static> Iterator for Range<'a, K> {
    type Item = (&'a K, u32);
    fn next(&mut self) -> Option<Self::Item> {
        self.step(0)
    }
}
