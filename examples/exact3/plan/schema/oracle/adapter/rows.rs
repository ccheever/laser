// The ABI crate isolates compiler-generated FFI from exact-plan's unsafe ban.
// Only Rust can lend an actual &mut Vec<R> to the unchanged caller.
pub mod schema {
    include!(env!("SCHEMA_BINDINGS"));
}
mod k {
    include!(env!("ROW_BINDINGS"));
}

pub trait Row: Copy {
    const LAYOUT: &'static [u8];
    fn project(cells: &[u64]) -> Self;
}

#[derive(Clone)]
pub struct Rows<R> {
    owned: Vec<R>,
    loan: Option<&'static [u8]>,
}

impl<R> Default for Rows<R> {
    fn default() -> Self {
        Self {
            owned: Vec::new(),
            loan: None,
        }
    }
}

impl<R: Row> Rows<R> {
    pub fn lent(bytes: &'static [u8]) -> Self {
        Self {
            owned: Vec::new(),
            loan: Some(bytes),
        }
    }
    pub fn is_lent(&self) -> bool {
        self.loan.is_some()
    }
    pub fn len(&self) -> usize {
        match self.loan {
            None => self.owned.len(),
            Some(b) => {
                k::plan_schema_rows_length(R::LAYOUT, b.len().try_into().unwrap()).unwrap() as usize
            }
        }
    }
    pub fn is_empty(&self) -> bool {
        empty(self.len().try_into().unwrap())
    }
    pub fn get(&self, i: usize) -> Option<R> {
        let Some(bytes) = self.loan else {
            return self
                .owned
                .get(wire(i.try_into().ok()?, self.owned.len())?)
                .copied();
        };
        let mut inline = [0; 16];
        let mut spill;
        let cells = if R::LAYOUT.len() <= inline.len() {
            &mut inline[..R::LAYOUT.len()]
        } else {
            spill = vec![0; R::LAYOUT.len()];
            spill.as_mut_slice()
        };
        k::plan_schema_wire_row(bytes, R::LAYOUT, i.try_into().ok()?, cells)
            .unwrap()
            .then(|| R::project(cells))
    }
    pub fn to_mut(&mut self) -> &mut Vec<R> {
        if let Some(bytes) = self.loan {
            let mut flat = vec![0; self.len() * R::LAYOUT.len()];
            let count = k::plan_schema_rows_unpack(bytes, R::LAYOUT, &mut flat).unwrap();
            assert_eq!(count as usize, self.len());
            self.owned = flat.chunks_exact(R::LAYOUT.len()).map(R::project).collect();
            self.loan = None;
        }
        &mut self.owned
    }
    pub fn iter(&self) -> RowsIter<'_, R> {
        RowsIter {
            rows: self,
            cursor: [0, self.len().try_into().unwrap()],
        }
    }
}

pub struct RowsIter<'a, R> {
    rows: &'a Rows<R>,
    cursor: [u32; 2],
}

impl<R: Row> RowsIter<'_, R> {
    fn step(&mut self, reverse: bool) -> Option<R> {
        let id = k::plan_schema_rows_step(&mut self.cursor, reverse).unwrap();
        if id == u32::MAX {
            None
        } else {
            self.rows.get(id as usize)
        }
    }
}
impl<R: Row> Iterator for RowsIter<'_, R> {
    type Item = R;
    fn next(&mut self) -> Option<R> {
        self.step(false)
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = k::plan_schema_remaining(self.cursor[0], self.cursor[1]).unwrap() as usize;
        (n, Some(n))
    }
}
impl<R: Row> DoubleEndedIterator for RowsIter<'_, R> {
    fn next_back(&mut self) -> Option<R> {
        self.step(true)
    }
}
impl<R: Row> ExactSizeIterator for RowsIter<'_, R> {}
impl<R: Row + std::fmt::Debug> std::fmt::Debug for Rows<R> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}
impl<R: Row + PartialEq> PartialEq for Rows<R> {
    fn eq(&self, rhs: &Self) -> bool {
        self.iter().eq(rhs.iter())
    }
}

pub fn wire(id: u32, n: usize) -> Option<usize> {
    let index = schema::plan_schema_wire(id, n.try_into().unwrap()).unwrap();
    (index != u32::MAX).then_some(index as usize)
}
pub fn span(start: u32, len: u32, limit: usize) -> std::ops::Range<u32> {
    let bits = schema::plan_schema_span(start, len, limit.try_into().unwrap()).unwrap();
    assert!(
        bits != u64::MAX || (start == u32::MAX && len == 0 && limit == u32::MAX as usize),
        "invalid span"
    );
    (bits as u32)..((bits >> 32) as u32)
}
pub fn indices(start: u32, len: u32, limit: usize) -> std::ops::Range<usize> {
    let r = span(start, len, limit);
    r.start as usize..r.end as usize
}
pub fn ordinal(names: &str, name: &str) -> Option<usize> {
    let id = schema::plan_schema_vocabulary(names.as_bytes(), name.as_bytes(), 0, true).unwrap();
    (id != u64::MAX).then_some(id as usize)
}
pub fn name(names: &'static str, id: u32) -> &'static str {
    let bits = schema::plan_schema_vocabulary(names.as_bytes(), &[], id, false).unwrap();
    &names[(bits as u32 as usize)..((bits >> 32) as usize)]
}
pub fn call(params: usize, defaults: usize, given: usize, locale: bool, mode: u32) -> usize {
    schema::plan_schema_call(
        params.try_into().unwrap(),
        defaults.try_into().unwrap(),
        given.try_into().expect("argument count exceeds u32"),
        locale,
        mode,
    )
    .unwrap() as usize
}
pub fn bit(mask: &[u8], id: u32) -> bool {
    schema::plan_schema_bit(mask, id).unwrap()
}

pub fn positions(n: usize) -> impl Iterator<Item = usize> {
    let mut cursor = [0, n.try_into().expect("row count exceeds u32")];
    std::iter::from_fn(move || {
        let i = k::plan_schema_rows_step(&mut cursor, false).unwrap();
        (i != u32::MAX).then_some(i as usize)
    })
}
pub fn empty(n: u32) -> bool {
    k::plan_schema_remaining(0, n).unwrap() == 0
}
