//! Lend opaque Copy payloads to K by block and row. Rust borrows are
//! scoped to one issued block. K owns all links, path copies and lengths.
use super::*;
use crate::page_cells::Column;
use exact_game_store::{Count, Work};
use std::{cell::RefCell, rc::Rc};

// Lift the two typed field loans back into a Data value for game codecs.
pub(super) trait Payload: Data + Copy + 'static {
    type Key: Copy + 'static;
    type Value: Copy + 'static;
    fn split(self) -> (Self::Key, Self::Value);
    fn pair(k: Self::Key, v: Self::Value) -> Self;
}
#[derive(Clone)]
struct Leaf<T: Payload> {
    keys: Column<T::Key>,
    values: Column<T::Value>,
}
impl<T: Payload> Leaf<T> {
    fn new(n: u32) -> Self {
        Self {
            keys: Column::new(n as usize),
            values: Column::new(n as usize),
        }
    }
    fn read(&self, i: u32) -> Option<T> {
        Some(T::pair(*self.keys.get(i)?, *self.values.get(i)?))
    }
    fn exchange(&mut self, i: u32, next: Option<T>) -> Option<T> {
        let fields = next.map(T::split);
        let key = self.keys.exchange(i, fields.map(|r| r.0));
        let value = self.values.exchange(i, fields.map(|r| r.1));
        key.zip(value).map(|(k, v)| T::pair(k, v))
    }
}
pub(super) struct Window<'a, T: Payload> {
    leaf: &'a mut Leaf<T>,
    start: u32,
    count: u32,
}
impl<T: Payload> Window<'_, T> {
    pub fn len(&self) -> usize {
        self.count as usize
    }
    pub fn key(&self, offset: u32) -> Option<&T::Key> {
        self.leaf.keys.get(self.start + offset)
    }
    pub fn write(&mut self, offset: u32, v: T::Value) {
        self.leaf
            .values
            .exchange(self.start + offset, Some(v))
            .unwrap();
    }
}

pub(super) struct Blocks<T: Payload> {
    words: Rc<RefCell<Vec<u64>>>,
    root: u64,
    bindings: crate::page_loans::Loans<Rc<Leaf<T>>>,
    width: u32,
    work: Work,
    state: GcPagesControl,
}
fn reserve(words: &mut Vec<u64>, need: u32) {
    let size = gc_pages_capacity(words.len().try_into().unwrap(), need).unwrap();
    assert_ne!(size, 0);
    words.resize(size as usize, 0);
}
impl<T: Payload> Drop for Blocks<T> {
    fn drop(&mut self) {
        let retired = gc_pages_blocks_drop(&mut self.words.borrow_mut(), self.root).unwrap();
        assert!(retired <= u32::MAX as u64);
        self.work.add(Count::PagedRetired, retired);
    }
}
impl<T: Payload> Clone for Blocks<T> {
    fn clone(&self) -> Self {
        let mut p = self.words.borrow_mut();
        let mut h = gc_pages_clone_loan(&mut p, self.root).unwrap();
        if h == 0 {
            reserve(&mut p, 1);
            h = gc_pages_clone_loan(&mut p, self.root).unwrap();
        }
        assert_ne!(h, 0);
        Self {
            words: self.words.clone(),
            root: h,
            bindings: self.bindings.clone(),
            width: self.width,
            work: self.work.clone(),
            state: self.state,
        }
    }
}
impl<T: Payload> PartialEq for Blocks<T> {
    fn eq(&self, b: &Self) -> bool {
        // Only the injected identity comparison requests this operation.
        gc_pages_same(
            &self.words.borrow(),
            &b.words.borrow(),
            self.root,
            b.root,
            Rc::ptr_eq(&self.words, &b.words),
        )
        .unwrap()
    }
}
impl<T: Payload> Blocks<T> {
    pub fn keyed() -> Self {
        let size = std::mem::size_of::<T>() as u64;
        let width = gc_pages_block_width(size).unwrap();
        let mut words = vec![];
        reserve(&mut words, 5);
        let root = gc_pages_blocks_new(&mut words, size).unwrap();
        assert_ne!(root, 0);
        let mut bindings = crate::page_loans::Loans::default();
        *bindings.at(0) = Some(Rc::new(Leaf::new(width)));
        Self {
            words: Rc::new(RefCell::new(words)),
            root,
            bindings,
            width,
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
        gc_paged_map_len(&self.words.borrow(), self.root)
            .unwrap()
            .try_into()
            .unwrap()
    }
    pub fn fields(&self, i: u32) -> Option<(&T::Key, &T::Value)> {
        let p = self.words.borrow();
        let r = gc_pages_block_at(&p, self.root, i).unwrap();
        if r.action == 0 {
            return None;
        }
        self.work.add(
            Count::MarkPagesProbed,
            gc_paged_map_depth(&p, self.root).unwrap() as u64,
        );
        let leaf = self.bindings.get(r.block).unwrap();
        Some((leaf.keys.get(r.row)?, leaf.values.get(r.row)?))
    }
    pub fn get(&self, i: u32) -> Option<T> {
        self.fields(i).map(|(k, v)| T::pair(*k, *v))
    }
    fn prepare(&mut self, i: u32, op: u32) -> GcPagesBlock {
        let mut p = self.words.borrow_mut();
        let r = loop {
            let r = gc_pages_block_write(&mut p, self.root, i, op).unwrap();
            if r.action != 4 {
                break r;
            }
            reserve(&mut p, r.need);
        };
        match r.action {
            1 => (),
            2 => {
                let cell = self.bindings.at(r.block);
                assert!(cell.is_none());
                *cell = Some(Rc::new(Leaf::new(r.width)));
                self.work.add(Count::PagesAllocated, 1);
            }
            3 => {
                let page = self.bindings.at(r.block).as_mut().unwrap();
                *page = Rc::new((**page).clone());
                self.work.add(Count::PagesAllocated, 1);
                self.work.add(Count::PagesCopied, 1);
                self.work.add(
                    Count::BytesCopied,
                    (std::mem::size_of::<T>() as u64) * u64::from(r.width),
                );
            }
            _ => panic!("refused typed page edit"),
        }
        self.work.add(Count::PagedSpine, r.spine as u64);
        self.work.add(Count::RowsWritten, 1);
        r
    }
    fn leaf(&mut self, r: GcPagesBlock) -> &mut Leaf<T> {
        Rc::get_mut(self.bindings.at(r.block).as_mut().unwrap()).unwrap()
    }
    pub fn get_mut(&mut self, i: u32) -> Option<&mut T::Value> {
        self.fields(i)?;
        let r = self.prepare(i, 0);
        self.leaf(r).values.get_mut(r.row)
    }
    pub fn replace(&mut self, i: u32, v: T::Value) -> T::Value {
        self.fields(i).unwrap();
        let r = self.prepare(i, 0);
        self.leaf(r).values.exchange(r.row, Some(v)).unwrap()
    }
    pub fn write_page(&mut self, i: u32) -> Option<Window<'_, T>> {
        self.fields(i)?;
        let r = self.prepare(i, 0);
        Some(Window {
            leaf: self.leaf(r),
            start: r.row,
            count: r.count,
        })
    }
    pub fn push(&mut self, t: T) {
        let r = self.prepare(self.len(), 1);
        assert!(self.leaf(r).exchange(r.row, Some(t)).is_none());
    }
    pub fn erase(&mut self, i: u32) {
        let r = self.prepare(i, 0);
        self.leaf(r).exchange(r.row, None).unwrap();
    }
    pub fn swap_remove_pair(&mut self, i: u32) -> Option<(T, Option<T>)> {
        let plan = gc_pages_swap_plan(&self.words.borrow(), self.root, i).unwrap();
        if plan.kind == 0 {
            return None;
        }
        let tail = plan.slot;
        let r = self.prepare(tail, 2);
        let end = self.leaf(r).exchange(r.row, None).unwrap();
        if r.trim != 0 {
            self.bindings.at(r.block).take().unwrap();
        }
        if plan.kind == 1 {
            return Some((end, None));
        }
        let dst = match plan.kind {
            2 => GcPagesBlock {
                row: plan.key as u32,
                ..r
            },
            3 => self.prepare(i, 0),
            _ => unreachable!(),
        };
        let old = self.leaf(dst).exchange(dst.row, Some(end)).unwrap();
        Some((old, Some(end)))
    }
    pub fn digest(&self, cached: bool) -> u64 {
        let mut bytes = Writer::new();
        let mut path = [0; 53];
        let mut reply = None;
        loop {
            let r = gc_pages_hash(
                &mut self.words.borrow_mut(),
                self.root,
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
            let leaf = self.bindings.get(r.key.try_into().unwrap()).unwrap();
            for row in (0..r.slot).filter_map(|j| leaf.read(j)) {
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
        let shared = Rc::ptr_eq(&self.words, &b.words) && gc_pages_skip(self.state, 0, 0).unwrap();
        loop {
            let r = gc_pages_blocks_next(
                &self.words.borrow(),
                &b.words.borrow(),
                self.root,
                b.root,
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
                self.bindings
                    .get(id)
                    .and_then(|p| p.read(j))
                    .encode(&mut left);
                b.bindings
                    .get(id)
                    .and_then(|p| p.read(j))
                    .encode(&mut right);
                let slot = gc_pages_changed_slot(
                    self.state,
                    id,
                    self.width,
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
