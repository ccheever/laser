//! Lend opaque Copy payloads to K by block and row. Rust borrows are
//! scoped to one issued block. K owns all links, path copies and lengths.
use super::*;
use crate::page_cells::{encode, tag, unpack, Bound, Views};
use exact_game_store::{Count, Work};
use std::{cell::RefCell, rc::Rc};

// Lift the two typed field loans back into a Data value for game codecs.
pub(super) trait Payload: Data + Copy + 'static {
    type Key: Copy + 'static;
    type Value: Copy + 'static;
    fn split(self) -> (Self::Key, Self::Value);
    fn pair(k: Self::Key, v: Self::Value) -> Self;
}

// Immutable game payloads alone need host-side storage. Each version
// retains the old handle binding across a detach. Numeric rows never
// allocate these loans.
#[derive(Clone, Default)]
struct Free(Option<Rc<(u32, Free)>>);
impl Drop for Free {
    fn drop(&mut self) {
        while let Some(head) = self.0.take() {
            let Ok((_, mut next)) = Rc::try_unwrap(head) else {
                break;
            };
            self.0 = next.0.take();
        }
    }
}
pub(super) struct Window<'a, T: Payload> {
    owner: &'a mut Blocks<T>,
    start: u32,
    count: u32,
}
impl<T: Payload> Window<'_, T> {
    pub fn len(&self) -> usize {
        self.count as usize
    }
    pub fn key(&self, offset: u32) -> Option<&T::Key> {
        self.owner.fields(self.start + offset).map(|p| p.0)
    }
    pub fn write(&mut self, offset: u32, v: T::Value) {
        self.owner.replace(self.start + offset, v);
    }
}
pub(super) struct Blocks<T: Payload> {
    pool: Rc<RefCell<Bound>>,
    table: GcBoundTable,
    loans: crate::page_loans::Loans<T>,
    free: Free,
    views: Views<(T::Key, T::Value)>,
    work: Work,
    state: GcPagesControl,
}
impl<T: Payload> Drop for Blocks<T> {
    fn drop(&mut self) {
        let mut p = self.pool.borrow_mut();
        let before = p.words[2];
        assert!(gc_bound_drop(&mut p.words, &mut self.table).unwrap());
        self.work.add(Count::PagedRetired, p.words[2] - before - 1);
    }
}
impl<T: Payload> Clone for Blocks<T> {
    fn clone(&self) -> Self {
        let mut p = self.pool.borrow_mut();
        assert!(gc_pages_private_epoch(&mut p.words).unwrap());
        let mut table = gc_bound_clone(&mut p.words, &self.table).unwrap();
        if table.root == 0 {
            p.grow(self.table.width);
            table = gc_bound_clone(&mut p.words, &self.table).unwrap();
        }
        assert_ne!(table.root, 0);
        Self {
            pool: self.pool.clone(),
            table,
            loans: self.loans.clone(),
            free: self.free.clone(),
            views: Views::default(),
            work: self.work.clone(),
            state: self.state,
        }
    }
}
impl<T: Payload> PartialEq for Blocks<T> {
    fn eq(&self, b: &Self) -> bool {
        gc_pages_same(
            &self.pool.borrow().words,
            &b.pool.borrow().words,
            self.table.root,
            b.table.root,
            Rc::ptr_eq(&self.pool, &b.pool),
        )
        .unwrap()
    }
}
impl<T: Payload> Blocks<T> {
    pub fn keyed() -> Self {
        let size = std::mem::size_of::<T>() as u64;
        let mut pool = Bound::default();
        pool.grow(gc_pages_block_width(size).unwrap());
        let table =
            gc_bound_new(&mut pool.words, size, tag::<T::Key>(), tag::<T::Value>()).unwrap();
        assert_ne!(table.root, 0);
        Self {
            pool: Rc::new(RefCell::new(pool)),
            table,
            loans: Default::default(),
            free: Free::default(),
            views: Views::default(),
            work: Work::default(),
            state: gc_pages_control(false).unwrap(),
        }
    }
    #[cfg(debug_assertions)]
    pub fn inject(&mut self, state: GcPagesControl) {
        self.state = state;
    }
    pub fn work(&self) -> Work {
        self.work.clone()
    }
    pub fn len(&self) -> u32 {
        gc_paged_map_len(&self.pool.borrow().words, self.table.root)
            .unwrap()
            .try_into()
            .unwrap()
    }
    fn row(&self, i: u32) -> GcBoundRow {
        let Bound { words, rows } = &mut *self.pool.borrow_mut();
        gc_bound_read(words, &self.table, rows, i).unwrap()
    }
    fn restore(&self, r: GcBoundRow) -> T {
        let key = unpack(r.key, |id| self.loans.get(id).unwrap().split().0);
        let value = unpack(r.value, |id| self.loans.get(id).unwrap().split().1);
        T::pair(key, value)
    }
    fn read(&self, i: u32) -> Option<T> {
        let r = self.row(i);
        if r.key.tag == 5 {
            assert!(i >= self.len());
            return None;
        }
        Some(self.restore(r))
    }
    pub fn fields(&self, i: u32) -> Option<(&T::Key, &T::Value)> {
        let item = self.read(i)?;
        self.work.add(
            Count::MarkPagesProbed,
            gc_paged_map_depth(&self.pool.borrow().words, self.table.root).unwrap() as u64,
        );
        let (k, v) = self.views.view(i, item.split());
        Some((k, v))
    }
    pub fn get(&self, i: u32) -> Option<T> {
        self.fields(i).map(|(k, v)| T::pair(*k, *v))
    }
    fn charge(&self, info: GcPagesBlock) {
        assert!((1..=3).contains(&info.action));
        if info.action != 1 {
            self.work.add(Count::PagesAllocated, 1);
        }
        if info.action == 3 {
            self.work.add(Count::PagesCopied, 1);
            self.work.add(
                Count::BytesCopied,
                std::mem::size_of::<T>() as u64 * u64::from(info.width),
            );
        }
        self.work.add(Count::PagedSpine, info.spine as u64);
        self.work.add(Count::RowsWritten, 1);
    }
    fn opaque(&self) -> bool {
        self.table.key == 4 || self.table.value == 4
    }
    fn handle(r: GcBoundRow) -> u32 {
        if r.key.tag == 4 {
            r.key.word
        } else {
            r.value.word
        }
    }
    fn put(&mut self, i: u32, t: T, id: u32) -> Option<T> {
        let (k, v) = t.split();
        let mut entry = GcBoundRow {
            key: encode(k),
            value: encode(v),
        };
        if entry.key.tag == 4 {
            entry.key.word = id;
        }
        if entry.value.tag == 4 {
            entry.value.word = id;
        }
        let mut pool = self.pool.borrow_mut();
        let info = gc_pages_loan_work(&pool.words, self.table.root, i).unwrap();
        let put = |p: &mut Bound| {
            gc_bound_put(&mut p.words, &self.table, &mut p.rows, i, &entry).unwrap()
        };
        let mut r = put(&mut pool);
        if r.key.tag == 5 {
            pool.grow(self.table.width);
            r = put(&mut pool);
        }
        assert_ne!(r.key.tag, 5);
        self.charge(info);
        let old = (r.key.tag != 0).then(|| self.restore(r));
        if self.opaque() {
            *self.loans.at(id) = Some(t);
        }
        self.views.invalidate(i);
        old
    }
    pub fn replace(&mut self, i: u32, v: T::Value) -> T::Value {
        let prior = self.row(i);
        let k = self.restore(prior).split().0;
        self.put(i, T::pair(k, v), Self::handle(prior))
            .unwrap()
            .split()
            .1
    }
    pub fn write_page(&mut self, i: u32) -> Option<Window<'_, T>> {
        let r = gc_pages_block_at(&self.pool.borrow().words, self.table.root, i).unwrap();
        (r.action != 0).then_some(Window {
            owner: self,
            start: i,
            count: r.count,
        })
    }
    pub fn push(&mut self, t: T) {
        let i = self.len();
        let id = if let Some(head) = self.free.0.take() {
            self.free = head.1.clone();
            head.0
        } else {
            i
        };
        assert!(self.put(i, t, id).is_none());
    }
    pub fn erase(&mut self, i: u32) {
        // Only the injected KeepVacancies fault deliberately leaves the
        // old row unreachable. The directory already forgot its key.
        assert!(self.read(i).is_some());
    }
    pub fn swap_remove_pair(&mut self, i: u32) -> Option<(T, Option<T>)> {
        let mut pool = self.pool.borrow_mut();
        let plan = gc_pages_swap_plan(&pool.words, self.table.root, i).unwrap();
        if plan.kind == 0 {
            return None;
        }
        let work = |slot| gc_pages_loan_work(&pool.words, self.table.root, slot).unwrap();
        let tail = work(plan.slot);
        let second = (plan.kind == 3).then(|| work(i));
        let mut moved = GcBoundRow::default();
        let mut take = |p: &mut Bound| {
            gc_bound_take(&mut p.words, &self.table, &mut p.rows, i, &mut moved).unwrap()
        };
        let mut old = take(&mut pool);
        if old.key.tag == 5 {
            pool.grow(self.table.width);
            old = take(&mut pool);
        }
        assert_ne!(old.key.tag, 5);
        self.charge(tail);
        if let Some(info) = second {
            self.charge(info)
        }
        let result = (
            self.restore(old),
            (moved.key.tag != 0).then(|| self.restore(moved)),
        );
        if self.opaque() {
            let id = Self::handle(old);
            self.loans.at(id).take().unwrap();
            self.free = Free(Some(Rc::new((id, self.free.clone()))));
        }
        self.views.invalidate(plan.slot);
        self.views.invalidate(i);
        Some(result)
    }
    pub fn digest(&self, cached: bool) -> u64 {
        let mut bytes = Writer::new();
        let mut path = [0; 53];
        let mut reply = None;
        loop {
            let r = gc_pages_hash(
                &mut self.pool.borrow_mut().words,
                self.table.root,
                &mut path,
                cached,
                reply.is_some(),
                reply.unwrap_or(0),
            )
            .unwrap();
            self.work.add(Count::PagedHashes, r.visits as u64);
            if r.kind == 0 {
                self.work.add(Count::PagedSpine, path[52]);
                return r.key;
            }
            assert_eq!(r.kind, 1);
            let mut sum = 0;
            let start = u32::try_from(r.key).unwrap() * self.table.width;
            for row in (0..r.slot).filter_map(|j| self.read(start + j)) {
                bytes.clear();
                row.encode(&mut bytes);
                self.work
                    .add(Count::BytesHashed, bytes.as_bytes().len() as u64);
                sum = gc_pages_block_sum(sum, bytes.as_bytes()).unwrap();
            }
            reply = Some(sum)
        }
    }
    pub fn changes(&self, b: &Self, mut visit: impl FnMut(u32)) {
        let mut path = [0; 23];
        let (mut left, mut right) = (Writer::new(), Writer::new());
        let shared = Rc::ptr_eq(&self.pool, &b.pool) && gc_pages_skip(self.state, 0, 0).unwrap();
        loop {
            let r = gc_pages_blocks_next(
                &self.pool.borrow().words,
                &b.pool.borrow().words,
                self.table.root,
                b.table.root,
                shared,
                &mut path,
            )
            .unwrap();
            self.work.add(Count::MarkPagesProbed, r.visits as u64);
            if r.kind == 0 {
                return;
            }
            assert!(matches!(r.kind, 1 | 2));
            let id: u32 = r.key.try_into().unwrap();
            for j in 0..r.slot {
                self.work.add(Count::RowMarksProbed, 1);
                left.clear();
                right.clear();
                let offset = id * self.table.width + j;
                self.read(offset).encode(&mut left);
                b.read(offset).encode(&mut right);
                let slot = gc_pages_changed_slot(
                    self.state,
                    id,
                    self.table.width,
                    j,
                    left.as_bytes(),
                    right.as_bytes(),
                )
                .unwrap();
                if slot != u32::MAX {
                    visit(slot)
                }
            }
            if r.kind == 2 {
                return;
            }
        }
    }
}
