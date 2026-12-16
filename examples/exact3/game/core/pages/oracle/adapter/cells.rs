//! Convert concrete fields at the ABI. Numeric loans point into the
//! generated K records. Only open game types require separate storage.
use crate::pages_abi::*;
use std::any::{Any, TypeId};

pub(crate) fn encode<T: Copy + 'static>(v: T) -> GcPagesCell {
    let a = &v as &dyn Any;
    let mut row = GcPagesCell::default();
    if let Some(&n) = a.downcast_ref::<u32>() {
        row.tag = 1;
        row.word = n;
    } else if let Some(&n) = a.downcast_ref::<i32>() {
        row.tag = 2;
        row.integer = n;
    } else if let Some(&n) = a.downcast_ref::<f32>() {
        row.tag = 3;
        row.number = n;
    } else {
        row.tag = 4;
    }
    row
}

fn field<T: 'static>(tag: u32, row: &GcPagesCell) -> &T {
    let value: &dyn Any = match tag {
        1 => &row.word,
        2 => &row.integer,
        3 => &row.number,
        _ => unreachable!(),
    };
    value.downcast_ref().unwrap()
}

pub(crate) struct Column<T: Copy + 'static> {
    pub rows: Vec<GcPagesCell>,
    pub opaque: Vec<Option<T>>,
}
impl<T: Copy + 'static> Clone for Column<T> {
    fn clone(&self) -> Self {
        let mut dst = Self::new(self.rows.len());
        assert!(gc_pages_copy_cells(&self.rows, &mut dst.rows).unwrap());
        dst.opaque.copy_from_slice(&self.opaque);
        dst
    }
}
impl<T: Copy + 'static> Column<T> {
    pub fn new(n: usize) -> Self {
        let numeric = [
            TypeId::of::<u32>(),
            TypeId::of::<i32>(),
            TypeId::of::<f32>(),
        ]
        .contains(&TypeId::of::<T>());
        Self {
            rows: vec![GcPagesCell::default(); n],
            opaque: if numeric { vec![] } else { vec![None; n] },
        }
    }
    pub fn get(&self, i: u32) -> Option<&T> {
        let tag = gc_pages_cell_at(&self.rows, i).unwrap();
        match tag {
            0 => None,
            4 => self.opaque[i as usize].as_ref(),
            _ => Some(field(tag, &self.rows[i as usize])),
        }
    }
    pub fn get_mut(&mut self, i: u32) -> Option<&mut T> {
        let tag = gc_pages_cell_at(&self.rows, i).unwrap();
        if tag == 0 {
            return None;
        }
        let row = &mut self.rows[i as usize];
        let value: &mut dyn Any = match tag {
            1 => &mut row.word,
            2 => &mut row.integer,
            3 => &mut row.number,
            4 => return self.opaque[i as usize].as_mut(),
            _ => unreachable!(),
        };
        Some(value.downcast_mut().unwrap())
    }
    pub fn exchange(&mut self, i: u32, value: Option<T>) -> Option<T> {
        let old = gc_pages_exchange_cell(&mut self.rows, i, value.map(encode).unwrap_or_default())
            .unwrap();
        assert_ne!(old.tag, 5);
        if !self.opaque.is_empty() {
            return std::mem::replace(&mut self.opaque[i as usize], value);
        }
        (old.tag != 0).then(|| *field(old.tag, &old))
    }
}

pub(crate) fn tag<T: 'static>() -> u32 {
    let id = TypeId::of::<T>();
    if id == TypeId::of::<u32>() {
        1
    } else if id == TypeId::of::<i32>() {
        2
    } else if id == TypeId::of::<f32>() {
        3
    } else {
        4
    }
}

pub(crate) fn unpack<T: Copy + 'static>(cell: GcPagesCell, opaque: impl FnOnce(u32) -> T) -> T {
    assert_eq!(cell.tag, tag::<T>());
    if cell.tag == 4 {
        opaque(cell.word)
    } else {
        *field(cell.tag, &cell)
    }
}

#[derive(Default)]
pub(crate) struct Bound {
    pub words: Vec<u64>,
    pub rows: Vec<GcBoundRow>,
}
impl Bound {
    pub fn grow(&mut self, width: u32) {
        let n = gc_pages_capacity(self.words.len().try_into().unwrap(), 8).unwrap();
        let capacity = gc_pages_extent(n, width).unwrap();
        assert_ne!(capacity, 0);
        let prior = self.rows.len().try_into().unwrap();
        self.words.resize(n as usize, 0);
        self.rows.resize(capacity as usize, GcBoundRow::default());
        assert!(gc_bound_reserve(&mut self.rows, &self.words, width, prior).unwrap());
    }
}

// The public API lends &K and &V beyond the FFI call. A sibling root
// may grow the shared buffer while that borrow lives. Materialize only
// requested references, clear them on edit and never clone the cache.
use std::cell::OnceCell;
type Chunk<T> = OnceCell<Box<[OnceCell<T>; 256]>>;
type Branch<T> = OnceCell<Box<[T; 256]>>;
pub(crate) struct Views<T>(Branch<Branch<Branch<Chunk<T>>>>);
impl<T> Default for Views<T> {
    fn default() -> Self {
        Self(OnceCell::new())
    }
}
impl<T> Views<T> {
    pub fn invalidate(&mut self, id: u32) {
        let [a, b, c, d] = id.to_be_bytes().map(usize::from);
        if let Some(page) = self
            .0
            .get_mut()
            .and_then(|v| v[a].get_mut())
            .and_then(|v| v[b].get_mut())
            .and_then(|v| v[c].get_mut())
        {
            page[d].take();
        }
    }
    pub fn view(&self, id: u32, value: T) -> &T {
        fn empty<X: Default>() -> Box<[X; 256]> {
            Vec::from_iter((0..256).map(|_| X::default()))
                .into_boxed_slice()
                .try_into()
                .ok()
                .unwrap()
        }
        let [a, b, c, d] = id.to_be_bytes().map(usize::from);
        self.0.get_or_init(empty)[a].get_or_init(empty)[b].get_or_init(empty)[c].get_or_init(empty)
            [d]
            .get_or_init(|| value)
    }
}
