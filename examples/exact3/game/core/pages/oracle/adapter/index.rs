// Directory and key roots are one shared K owner. The public references
// and arbitrary game-defined payloads cannot borrow through RefCell.
use crate::data::Data;
use crate::page_cells::{encode, tag, unpack, Bound, Views};
use crate::pages_abi::*;
use exact_game_store::{Count, Work};
use std::{cell::RefCell, rc::Rc};

type Path = [u32; 40];
#[derive(Default)]
struct Pools {
    p: Vec<u64>,
    keys: Bound,
}
impl Pools {
    fn grow(&mut self) {
        let n = gc_pages_capacity(self.p.len().try_into().unwrap(), 8).unwrap();
        assert_ne!(n, 0);
        self.p.resize(n as usize, 0);
        self.keys.grow(64)
    }
}
pub(crate) struct Index<K: Data + Copy + Ord + 'static> {
    pool: Rc<RefCell<Pools>>,
    table: GcTicketIndex,
    loans: crate::page_loans::Loans<K>,
    views: Views<K>,
    pub work: Work,
}
impl<K: Data + Copy + Ord + 'static> Drop for Index<K> {
    fn drop(&mut self) {
        let Pools { p, keys } = &mut *self.pool.borrow_mut();
        assert!(gc_ticket_drop(p, &mut keys.words, &mut self.table).unwrap());
    }
}
impl<K: Data + Copy + Ord + 'static> Clone for Index<K> {
    fn clone(&self) -> Self {
        let mut pool = self.pool.borrow_mut();
        let fork = |v: &mut Pools| {
            assert!(gc_pages_private_epoch(&mut v.p).unwrap());
            assert!(gc_pages_private_epoch(&mut v.keys.words).unwrap());
            gc_ticket_clone(&mut v.p, &mut v.keys.words, &self.table).unwrap()
        };
        let mut table = fork(&mut pool);
        if table.root == 0 {
            pool.grow();
            table = fork(&mut pool);
        }
        assert!(table.root != 0 && table.keys.root != 0);
        Self {
            pool: self.pool.clone(),
            table,
            loans: self.loans.clone(),
            views: Views::default(),
            work: self.work.clone(),
        }
    }
}
fn labelled<K: Data>(k: &K) -> GcLabelled {
    let bytes = crate::data::encode(k);
    assert_eq!(bytes.len(), 8);
    GcLabelled {
        id: u32::from_le_bytes(bytes[..4].try_into().unwrap()),
        label: u32::from_le_bytes(bytes[4..].try_into().unwrap()),
    }
}
pub(crate) fn compare<K: Data + Ord + Copy + 'static>(left: &K, right: &K) -> u32 {
    let state = GcOrdProbe {
        code: 2,
        left: encode(*left),
        right: encode(*right),
        ..Default::default()
    };
    answer(state, left, right)
}
fn answer<K: Data + Ord + 'static>(mut state: GcOrdProbe, left: &K, right: &K) -> u32 {
    if state.left.tag != 4 {
        return gc_ord_number(&state).unwrap();
    }
    // Only this registered operation ignores one of its encoded fields.
    // Rebase the handles into a two-element argument loan in K's order.
    if std::any::type_name::<K>() == "suite::paged_comparison::Labelled" {
        state.left.word = 0;
        state.right.word = 1;
        return gc_ord_labelled(&state, &[labelled(left), labelled(right)]).unwrap();
    }
    (left.cmp(right) as i32 + 2) as u32
}
impl<K: Data + Copy + Ord + 'static> Index<K> {
    pub fn new() -> Self {
        let mut pool = Pools::default();
        pool.grow();
        let table = gc_ticket_new(&mut pool.p, &mut pool.keys.words, tag::<K>()).unwrap();
        assert!(table.root != 0 && table.keys.root != 0);
        Self {
            pool: Rc::new(RefCell::new(pool)),
            table,
            loans: Default::default(),
            views: Views::default(),
            work: Work::default(),
        }
    }
    fn restore(&self, cell: GcPagesCell) -> K {
        unpack(cell, |id| *self.loans.get(id).unwrap())
    }
    fn key(&self, id: u64) -> &K {
        let keys = &mut self.pool.borrow_mut().keys;
        let cell = gc_ticket_key(&keys.words, &self.table, &mut keys.rows, id).unwrap();
        self.views.view(id.try_into().unwrap(), self.restore(cell))
    }
    pub fn len(&self) -> usize {
        gc_paged_map_len(&self.pool.borrow().p, self.table.root).unwrap() as usize
    }
    pub fn depth(&self) -> usize {
        gc_paged_map_depth(&self.pool.borrow().p, self.table.root).unwrap() as usize
    }
    pub fn first_key(&self) -> Option<&K> {
        let r = gc_paged_map_first_key(&self.pool.borrow().p, self.table.root).unwrap();
        (r.kind == 1).then(|| self.key(r.key))
    }
    fn seek(&self, path: &mut Path, key: Option<&K>, mode: u32) -> GcPagesRead {
        let mut query = key.copied().map(encode).unwrap_or(GcPagesCell {
            tag: self.table.tag,
            ..Default::default()
        });
        if query.tag == 4 {
            query.word = u32::MAX;
        }
        let mut state = {
            let Pools { p, keys } = &mut *self.pool.borrow_mut();
            if query.tag != 4 && mode != 1 {
                let r = gc_ticket_seek(
                    p,
                    &keys.words,
                    &self.table,
                    &mut keys.rows,
                    path,
                    query,
                    mode,
                )
                .unwrap();
                assert!(r.kind <= 1);
                self.work.add(Count::PagedSpine, r.visits as u64);
                return r;
            }
            gc_ord_begin(
                p,
                &keys.words,
                &self.table,
                &mut keys.rows,
                path,
                query,
                mode,
            )
            .unwrap()
        };
        while state.code == 2 {
            let order = if state.left.tag != 4 {
                gc_ord_number(&state).unwrap()
            } else {
                let operand = |c: GcPagesCell| {
                    if c.word == u32::MAX {
                        key.unwrap()
                    } else {
                        self.loans.get(c.word).unwrap()
                    }
                };
                answer(state, operand(state.left), operand(state.right))
            };
            // No pool borrow is held while an arbitrary game Ord runs.
            let Pools { p, keys } = &mut *self.pool.borrow_mut();
            let code = gc_ord_resume(
                p,
                &keys.words,
                &self.table,
                &mut keys.rows,
                path,
                &mut state,
                order,
            )
            .unwrap();
            assert_eq!(code, state.code);
        }
        assert!(state.code <= 1);
        self.work.add(Count::PagedSpine, state.visits as u64);
        GcPagesRead {
            kind: state.code,
            key: state.ticket,
            slot: state.slot,
            visits: state.visits,
        }
    }
    pub fn get(&self, key: &K) -> Option<(&K, u32)> {
        let r = self.seek(&mut [0; 40], Some(key), 0);
        (r.kind == 1).then(|| (self.key(r.key), r.slot))
    }
    fn edit(&mut self, key: Option<K>, op: u32, slot: u32) -> Option<(K, u32)> {
        let mut path = [0; 40];
        let hit = self.seek(&mut path, key.as_ref(), if key.is_none() { 5 } else { 1 });
        let mut pool = self.pool.borrow_mut();
        let id = gc_pages_ticket(&pool.p, self.table.root).unwrap();
        let mut cell = key.map(encode).unwrap_or(GcPagesCell {
            tag: self.table.tag,
            ..Default::default()
        });
        if cell.tag == 4 {
            cell.word = id;
        }
        let commit = |v: &mut Pools| {
            gc_ticket_commit(
                &mut v.p,
                &mut v.keys.words,
                &self.table,
                &mut v.keys.rows,
                &path,
                op,
                cell,
                slot,
            )
            .unwrap()
        };
        let mut r = commit(&mut pool);
        if r.code == 2 {
            pool.grow();
            r = commit(&mut pool);
        }
        assert!(r.code <= 1);
        let old = (r.code == 1).then(|| (self.restore(r.key), r.slot));
        self.work.add(Count::PagesCopied, r.copies as u64);
        self.work.add(Count::RowsWritten, r.written as u64);
        match (op, r.code) {
            (0, 0) => {
                self.views.invalidate(id);
                if cell.tag == 4 {
                    *self.loans.at(id) = key;
                }
            }
            (1, 1) => {
                self.views.invalidate(hit.key.try_into().unwrap());
                if r.key.tag == 4 {
                    self.loans.at(r.key.word).take().unwrap();
                }
            }
            _ => (),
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
                &mut self.pool.borrow_mut().p,
                self.table.root,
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
            &self.pool.borrow().p,
            &before.pool.borrow().p,
            self.table.root,
            before.table.root,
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
                &self.pool.borrow().p,
                &before.pool.borrow().p,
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
                    order = compare(x, y);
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
pub(crate) struct Range<'a, K: Data + Copy + Ord + 'static> {
    owner: &'a Index<K>,
    path: Path,
    reseek: bool,
}
impl<'a, K: Data + Copy + Ord + 'static> Range<'a, K> {
    fn head(&self) -> &K {
        let r = gc_pages_head(&self.owner.pool.borrow().p, &self.path).unwrap();
        self.owner.key(r.key)
    }
    fn step(&mut self, action: u32) -> Option<(&'a K, u32)> {
        let r = gc_pages_step(
            &self.owner.pool.borrow().p,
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
impl<'a, K: Data + Copy + Ord + 'static> Iterator for Range<'a, K> {
    type Item = (&'a K, u32);
    fn next(&mut self) -> Option<Self::Item> {
        self.step(0)
    }
}
