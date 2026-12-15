//! Lend opaque Copy payloads to K by block and row. Rust borrows are
//! scoped to one issued block. K owns all links, path copies and lengths.
use super::*;
use exact_game_store::{Count, Work};
use std::{cell::RefCell, rc::Rc};
type Cells<T> = Rc<Vec<Option<T>>>;

pub(super) struct Blocks<T: Data + Copy> {
    words: Rc<RefCell<Vec<u64>>>,
    root: u64,
    bindings: crate::page_loans::Loans<Cells<T>>,
    width: u32,
    work: Work,
    state: GcPagesControl,
}
fn reserve(words: &mut Vec<u64>, need: u32) {
    let size = gc_pages_capacity(words.len().try_into().unwrap(), need).unwrap();
    assert_ne!(size, 0);
    words.resize(size as usize, 0);
}
impl<T: Data + Copy> Drop for Blocks<T> {
    fn drop(&mut self) {
        let retired = gc_pages_blocks_drop(&mut self.words.borrow_mut(), self.root).unwrap();
        assert!(retired <= u32::MAX as u64);
        self.work.add(Count::PagedRetired, retired);
    }
}
impl<T: Data + Copy> Clone for Blocks<T> {
    fn clone(&self) -> Self {
        let mut p = self.words.borrow_mut();
        let mut h = gc_paged_map_clone(&mut p, self.root).unwrap();
        if h == 0 {
            reserve(&mut p, 1);
            h = gc_paged_map_clone(&mut p, self.root).unwrap();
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
impl<T: Data + Copy> PartialEq for Blocks<T> {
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
impl<T: Data + Copy> Blocks<T> {
    pub fn keyed() -> Self {
        let size = std::mem::size_of::<T>() as u64;
        let width = gc_pages_block_width(size).unwrap();
        let mut words = vec![];
        reserve(&mut words, 5);
        let root = gc_pages_blocks_new(&mut words, size).unwrap();
        assert_ne!(root, 0);
        let mut bindings = crate::page_loans::Loans::default();
        *bindings.at(0) = Some(Rc::new(vec![None; width as usize]));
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
    pub fn get(&self, i: u32) -> Option<&T> {
        let p = self.words.borrow();
        let r = gc_pages_block_at(&p, self.root, i).unwrap();
        if r.action == 0 {
            return None;
        }
        self.work.add(
            Count::MarkPagesProbed,
            gc_paged_map_depth(&p, self.root).unwrap() as u64,
        );
        self.bindings.get(r.block).unwrap()[r.row as usize].as_ref()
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
                *cell = Some(Rc::new(vec![None; r.width as usize]));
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
    fn span(&mut self, r: GcPagesBlock) -> &mut [Option<T>] {
        let page = self.bindings.at(r.block).as_mut().unwrap();
        let slice = Rc::get_mut(page).unwrap();
        &mut slice[r.row as usize..][..r.count as usize]
    }
    pub fn get_mut(&mut self, i: u32) -> Option<&mut T> {
        self.get(i)?;
        let r = self.prepare(i, 0);
        self.span(r)[0].as_mut()
    }
    pub fn write_page(&mut self, i: u32) -> Option<&mut [Option<T>]> {
        self.get(i)?;
        let r = self.prepare(i, 0);
        Some(self.span(r))
    }
    pub fn push(&mut self, t: T) {
        let r = self.prepare(self.len(), 1);
        self.span(r)[0] = Some(t);
    }
    pub fn erase(&mut self, i: u32) {
        let r = self.prepare(i, 0);
        self.span(r)[0] = None;
    }
    pub fn swap_remove_pair(&mut self, i: u32) -> Option<(T, Option<T>)> {
        let plan = gc_pages_swap_plan(&self.words.borrow(), self.root, i).unwrap();
        if plan.kind == 0 {
            return None;
        }
        let tail = plan.slot;
        let r = self.prepare(tail, 2);
        let end = self.span(r)[0].take().unwrap();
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
        let old = self.span(dst)[0].replace(end).unwrap();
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
            for row in self.bindings.get(r.key.try_into().unwrap()).unwrap()[..r.slot as usize]
                .iter()
                .flatten()
            {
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
                    .and_then(|p| p[j as usize])
                    .encode(&mut left);
                b.bindings
                    .get(id)
                    .and_then(|p| p[j as usize])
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
