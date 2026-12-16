use super::{k, word};
use contract_syntax::*;

#[derive(Default)]
struct Document {
    rows: Vec<u32>,
    cells: Vec<u64>,
    ranges: Vec<u32>,
    kinds: Vec<u8>,
    edges: Vec<u32>,
    text: Vec<u8>,
}
trait Put {
    fn put(&self, store: &mut Document) -> u64;
}
const NONE: u64 = u32::MAX as u64;
impl Document {
    fn row(&mut self, kind: u32, tag: u32, values: &[u64]) -> u64 {
        let at = word(self.cells.len());
        self.cells.extend(values);
        self.rows.extend([kind, tag, at, word(self.cells.len())]);
        (self.rows.len() / 4 - 1) as u64
    }
    fn text(&mut self, text: &str) -> u64 {
        let start = word(self.text.len());
        self.text.extend(text.as_bytes());
        self.ranges.extend([start, word(self.text.len())]);
        self.kinds.push(0);
        (self.kinds.len() - 1) as u64
    }
    fn string(&self, id: u32) -> &[u8] {
        let at = 2 * id as usize;
        &self.text[self.ranges[at] as usize..self.ranges[at + 1] as usize]
    }
    fn list(&mut self, ids: &[u32]) -> u64 {
        let start = word(self.edges.len());
        self.edges.extend(ids);
        self.ranges.extend([start, word(self.edges.len())]);
        self.kinds.push(1);
        (self.kinds.len() - 1) as u64
    }
    fn file(&mut self, field: usize, ids: &[u32]) {
        let empty = self.list(&[]);
        let ranges = self.row(17, 0, &[empty]);
        let mut fields = [empty; 29];
        fields[0] = self.row(16, 0, &[empty, empty, empty, empty, ranges, NONE, NONE]);
        for i in [1, 15, 16, 27] {
            fields[i] = NONE;
        }
        fields[field] = self.list(ids);
        self.row(20, 0, &fields);
    }
    fn read(&self, generation: u32, target: u32, dst: &mut [u32]) -> u32 {
        let r = k::cl_col_document(
            generation,
            target,
            &self.rows,
            &self.cells,
            &self.ranges,
            &self.kinds,
            &self.edges,
            &self.text,
            dst,
        )
        .unwrap();
        assert_ne!(r, u32::MAX);
        r.checked_sub(1).expect("missing syntax projection")
    }
    fn attrs(&mut self, generation: u32, attrs: &[Attr]) -> Vec<u32> {
        // A slice has no parent at the ABI. Carry the ordered attributes
        // in one style declaration without adding a class to the file.
        let name = self.text("");
        let empty = self.list(&[]);
        let values = attrs.put(self);
        let span = attrs[0].span.put(self);
        let style = self.row(29, 0, &[name, NONE, empty, values, empty, span]);
        self.file(7, &[style as u32]);
        let mut result = vec![0; attrs.len() * 6];
        assert_eq!(
            self.read(generation, u32::MAX, &mut result) as usize,
            attrs.len()
        );
        result
    }
}
impl Put for Span {
    fn put(&self, w: &mut Document) -> u64 {
        w.row(
            2,
            0,
            &[self.line, self.col, self.end_col, self.source_id, 0].map(u64::from),
        )
    }
}
impl Put for String {
    fn put(&self, w: &mut Document) -> u64 {
        w.text(self)
    }
}
impl Put for f64 {
    fn put(&self, _: &mut Document) -> u64 {
        self.to_bits()
    }
}
impl Put for bool {
    fn put(&self, _: &mut Document) -> u64 {
        u64::from(*self)
    }
}
impl Put for std::num::NonZeroU32 {
    fn put(&self, _: &mut Document) -> u64 {
        self.get().into()
    }
}
impl<T: Put> Put for Option<T> {
    fn put(&self, w: &mut Document) -> u64 {
        self.as_ref().map_or(NONE, |x| x.put(w))
    }
}
impl<T: Put> Put for [T] {
    fn put(&self, w: &mut Document) -> u64 {
        let ids = self
            .iter()
            .map(|x| u32::try_from(x.put(w)).unwrap())
            .collect::<Vec<_>>();
        w.list(&ids)
    }
}
pub(super) fn words(attrs: &[Attr]) -> Vec<u32> {
    if attrs.is_empty() {
        return vec![];
    }
    let mut store = Document::default();
    let rows = store.attrs(1, attrs);
    rows.chunks_exact(6)
        .flat_map(|r| {
            let name = k::cl_col_attr(store.string(r[0])).unwrap();
            let value = if r[4] == u32::MAX {
                0
            } else {
                k::cl_col_string(store.string(r[4])).unwrap()
            };
            let bits = u64::from(r[2]) | (u64::from(r[3]) << 32);
            [name, value, r[1], k::cl_col_points(r[1], bits).unwrap()]
        })
        .collect()
}
pub(super) fn written(generation: u32, attr: &Attr) -> bool {
    Document::default().attrs(generation, std::slice::from_ref(attr))[5] != 0
}
pub(super) fn function(generation: u32, fns: &[FnDecl], idx: u32) -> &FnDecl {
    let mut store = Document::default();
    let ids = fns
        .iter()
        .map(|f| f.put(&mut store) as u32)
        .collect::<Vec<_>>();
    store.file(20, &ids);
    let node = store.read(generation, idx, &mut []);
    let i = ids
        .iter()
        .position(|&id| {
            let at = store.rows[4 * id as usize + 2] as usize;
            store.cells[at + 3] == u64::from(node)
        })
        .unwrap();
    &fns[i]
}
impl<T: Put> Put for Vec<T> {
    fn put(&self, store: &mut Document) -> u64 {
        self.as_slice().put(store)
    }
}
impl<T: Put> Put for Box<T> {
    fn put(&self, store: &mut Document) -> u64 {
        self.as_ref().put(store)
    }
}

pub(super) fn literal(generation: u32, expr: &Expr) -> [u32; 3] {
    let a = Attr {
        name: String::new(),
        value: expr.clone(),
        span: expr.span(),
        written: false,
    };
    let row = Document::default().attrs(generation, &[a]);
    [row[1], row[2], row[3]]
}
