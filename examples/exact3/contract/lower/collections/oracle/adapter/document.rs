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
// A generated recursive match can exhaust the host test stack even when
// the K visit stack fits. Emit exactly the same postorder rows iteratively.
enum Task<'a> {
    Child(&'a dyn Put),
    Row(u32, u32, usize),
    List(usize),
    Scalar(u64),
    Text(&'a str),
    Span(Span),
}
trait Put {
    fn queue<'a>(&'a self, tasks: &mut Vec<Task<'a>>);
    fn put(&self, store: &mut Document) -> u64 {
        let mut tasks = Vec::new();
        let mut values = Vec::new();
        self.queue(&mut tasks);
        while let Some(task) = tasks.pop() {
            match task {
                Task::Child(x) => x.queue(&mut tasks),
                Task::Scalar(n) => values.push(n),
                Task::Text(s) => values.push(store.text(s)),
                Task::Span(s) => values.push(store.row(
                    2,
                    0,
                    &[s.line, s.col, s.end_col, s.source_id, 0].map(u64::from),
                )),
                Task::Row(kind, tag, count) => {
                    let start = values.len() - count;
                    let id = store.row(kind, tag, &values[start..]);
                    values.truncate(start);
                    values.push(id);
                }
                Task::List(count) => {
                    let start = values.len() - count;
                    let ids = values
                        .drain(start..)
                        .map(|id| u32::try_from(id).unwrap())
                        .collect::<Vec<_>>();
                    values.push(store.list(&ids));
                }
            }
        }
        assert_eq!(values.len(), 1);
        values[0]
    }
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
        let values = attrs.put(self);
        self.project(generation, values, attrs.len(), attrs[0].span)
    }
    fn project(&mut self, generation: u32, values: u64, count: usize, span: Span) -> Vec<u32> {
        // A slice has no parent at the ABI. Carry the ordered attributes
        // in one style declaration without adding a class to the file.
        let name = self.text("");
        let empty = self.list(&[]);
        let span = span.put(self);
        let style = self.row(29, 0, &[name, NONE, empty, values, empty, span]);
        self.file(7, &[style as u32]);
        let mut result = vec![0; count * 6];
        assert_eq!(self.read(generation, u32::MAX, &mut result) as usize, count);
        result
    }
}
macro_rules! leaf {
    ($ty:ty, $value:ident, $body:expr) => {
        impl Put for $ty {
            fn queue<'a>(&'a self, tasks: &mut Vec<Task<'a>>) {
                let $value = self;
                tasks.push($body);
            }
        }
    };
}
leaf!(Span, s, Task::Span(*s));
leaf!(String, s, Task::Text(s));
leaf!(f64, n, Task::Scalar(n.to_bits()));
leaf!(bool, b, Task::Scalar(u64::from(*b)));
leaf!(std::num::NonZeroU32, n, Task::Scalar(n.get().into()));

impl<T: Put> Put for Option<T> {
    fn queue<'a>(&'a self, tasks: &mut Vec<Task<'a>>) {
        tasks.push(match self {
            Some(x) => Task::Child(x),
            None => Task::Scalar(NONE),
        });
    }
}
impl<T: Put> Put for [T] {
    fn queue<'a>(&'a self, tasks: &mut Vec<Task<'a>>) {
        tasks.push(Task::List(self.len()));
        tasks.extend(self.iter().rev().map(|x| Task::Child(x)));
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
    fn queue<'a>(&'a self, tasks: &mut Vec<Task<'a>>) {
        self.as_slice().queue(tasks)
    }
}
impl<T: Put> Put for Box<T> {
    fn queue<'a>(&'a self, tasks: &mut Vec<Task<'a>>) {
        tasks.push(Task::Child(self.as_ref()))
    }
}

pub(super) fn literal(generation: u32, expr: &Expr) -> [u32; 3] {
    // Borrow the expression. Cloning and dropping an Attr would recurse
    // through the whole tree even with an iterative serializer.
    let mut store = Document::default();
    let name = store.text("");
    let value = expr.put(&mut store);
    let span = expr.span().put(&mut store);
    let attr = store.row(55, 0, &[name, value, span, 0]);
    let attrs = store.list(&[attr as u32]);
    let row = store.project(generation, attrs, 1, expr.span());
    [row[1], row[2], row[3]]
}
