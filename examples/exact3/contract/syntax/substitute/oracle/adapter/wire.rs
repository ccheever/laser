use crate::*;
use std::collections::{BTreeMap, BTreeSet};
pub const NONE: u32 = u32::MAX;
pub fn narrow(n: u64) -> u32 {
    n.try_into().unwrap()
}
#[derive(Clone, Default)]
pub struct Input {
    pub rows: Vec<u32>,
    pub cells: Vec<u64>,
    pub ranges: Vec<u32>,
    pub kinds: Vec<u8>,
    pub edges: Vec<u32>,
    pub bytes: Vec<u8>,
    pub p: [u32; 24],
}
pub type Output = Input;
impl Input {
    pub fn new(op: u32) -> Self {
        let mut w = Self {
            p: [NONE; 24],
            ..Default::default()
        };
        w.p[5] = op;
        w
    }
    pub fn row(&mut self, kind: u32, tag: u32, cells: &[u64]) -> u64 {
        let id = self.rows.len() / 4;
        let lo = self.cells.len();
        self.cells.extend(cells);
        self.rows.extend([
            kind,
            tag,
            lo.try_into().unwrap(),
            self.cells.len().try_into().unwrap(),
        ]);
        id as u64
    }
    fn range(&mut self, kind: u32, n: usize) -> u64 {
        let id = self.kinds.len();
        let end = if kind == 0 {
            self.bytes.len()
        } else {
            self.edges.len()
        };
        self.kinds.push(kind as u8);
        self.ranges
            .extend([u32::try_from(end - n).unwrap(), end.try_into().unwrap()]);
        id as u64
    }
    pub fn list(&mut self, ids: Vec<u32>) -> u32 {
        self.edges.extend(&ids);
        narrow(self.range(1, ids.len()))
    }
    pub fn put<T: Wire>(&mut self, x: &T) -> u32 {
        narrow(x.write(self))
    }
    pub fn get<T: Wire>(&self, id: u32) -> T {
        T::read(self, id.into())
    }
    pub fn set(&mut self, s: &BTreeSet<String>) -> u32 {
        let ids = s.iter().map(|n| self.put(n)).collect();
        self.list(ids)
    }
    pub fn map<T: Wire>(&mut self, m: &BTreeMap<String, T>, kind: u32) -> u32 {
        let pairs = m
            .iter()
            .map(|(key, val)| {
                let k = key.write(self);
                let v = val.write(self);
                narrow(self.row(kind, 0, &[k, v]))
            })
            .collect();
        self.list(pairs)
    }
    pub fn lengths(&mut self) {
        self.p[..5].copy_from_slice(
            &[
                self.rows.len() / 4,
                self.cells.len(),
                self.kinds.len(),
                self.edges.len(),
                self.bytes.len(),
            ]
            .map(|v| v.try_into().unwrap()),
        )
    }
    pub fn invoke(&self) -> Self {
        let mut n = 64 + self.rows.len() + self.edges.len();
        loop {
            let mut d = self.clone();
            d.lengths();
            d.rows.resize(d.rows.len() + 4 * n, 0);
            d.cells.resize(d.cells.len() + 5 * n, 0);
            d.ranges.resize(d.ranges.len() + 2 * n, 0);
            d.kinds.resize(d.kinds.len() + n, 0);
            d.edges.resize(d.edges.len() + n, 0);
            d.bytes.resize(d.bytes.len() + 8 * n, 0);
            let mut scratch = vec![0; 8 * n];
            if su::cs_su_run(
                &mut d.p,
                &mut d.rows,
                &mut d.cells,
                &mut d.ranges,
                &mut d.kinds,
                &mut d.edges,
                &mut d.bytes,
                &mut scratch,
            )
            .unwrap()
                != 0
            {
                return d;
            }
            n = n.checked_mul(2).unwrap();
            assert!(n <= u32::MAX as usize / 8, "document too large");
        }
    }
    pub fn run<T: Wire>(&self) -> T {
        let d = self.invoke();
        d.get(d.p[16])
    }
    fn window(&self, id: u64) -> std::ops::Range<usize> {
        let i = id as usize * 2;
        self.ranges[i] as usize..self.ranges[i + 1] as usize
    }
    fn fields(&self, id: u64, kind: u32) -> (u32, &[u64]) {
        let i = id as usize * 4;
        assert_eq!(self.rows[i], kind);
        (
            self.rows[i + 1],
            &self.cells[self.rows[i + 2] as usize..self.rows[i + 3] as usize],
        )
    }
}
pub trait Wire: Sized {
    fn write(&self, w: &mut Input) -> u64;
    fn read(d: &Output, id: u64) -> Self;
}
impl Wire for String {
    fn write(&self, w: &mut Input) -> u64 {
        w.bytes.extend(self.as_bytes());
        w.range(0, self.len())
    }
    fn read(d: &Output, id: u64) -> Self {
        String::from_utf8(d.bytes[d.window(id)].to_vec()).unwrap()
    }
}
impl<T: Wire> Wire for Vec<T> {
    fn write(&self, w: &mut Input) -> u64 {
        let items: Vec<u32> = self
            .iter()
            .map(|v| v.write(w).try_into().unwrap())
            .collect();
        w.edges.extend(items);
        w.range(1, self.len())
    }
    fn read(d: &Output, id: u64) -> Self {
        d.edges[d.window(id)]
            .iter()
            .map(|&i| T::read(d, i.into()))
            .collect()
    }
}
impl<T: Wire> Wire for Option<T> {
    fn write(&self, w: &mut Input) -> u64 {
        self.as_ref().map_or(u64::from(u32::MAX), |v| v.write(w))
    }
    fn read(d: &Output, id: u64) -> Self {
        (id != u64::from(u32::MAX)).then(|| T::read(d, id))
    }
}
impl<T: Wire> Wire for Box<T> {
    fn write(&self, w: &mut Input) -> u64 {
        (**self).write(w)
    }
    fn read(d: &Output, id: u64) -> Self {
        Box::new(T::read(d, id))
    }
}
impl Wire for u32 {
    fn write(&self, _: &mut Input) -> u64 {
        (*self).into()
    }
    fn read(_: &Output, id: u64) -> Self {
        id.try_into().unwrap()
    }
}
impl Wire for bool {
    fn write(&self, _: &mut Input) -> u64 {
        (*self).into()
    }
    fn read(_: &Output, id: u64) -> Self {
        id != 0
    }
}
impl Wire for std::num::NonZeroU32 {
    fn write(&self, _: &mut Input) -> u64 {
        self.get().into()
    }
    fn read(_: &Output, id: u64) -> Self {
        Self::new(id.try_into().unwrap()).unwrap()
    }
}
impl Wire for f64 {
    fn write(&self, _: &mut Input) -> u64 {
        self.to_bits()
    }
    fn read(_: &Output, id: u64) -> Self {
        Self::from_bits(id)
    }
}
impl Wire for usize {
    fn write(&self, _: &mut Input) -> u64 {
        *self as u64
    }
    fn read(_: &Output, id: u64) -> Self {
        id.try_into().unwrap()
    }
}
impl Wire for Span {
    fn write(&self, w: &mut Input) -> u64 {
        w.row(
            2,
            0,
            &[
                self.line,
                self.col,
                self.end_col,
                self.source_id,
                self.expression.map_or(0, |n| n.get()),
            ]
            .map(u64::from),
        )
    }
    fn read(d: &Output, id: u64) -> Self {
        let a = d.fields(id, 2).1;
        let mut s = Span::at(narrow(a[0]), narrow(a[1]), narrow(a[2]), narrow(a[3]));
        s.expression = std::num::NonZeroU32::new(narrow(a[4]));
        s
    }
}
impl Wire for (String, Vec<Stmt>) {
    fn write(&self, w: &mut Input) -> u64 {
        let a = [self.0.write(w), self.1.write(w)];
        w.row(182, 0, &a)
    }
    fn read(d: &Output, id: u64) -> Self {
        let a = d.fields(id, 182).1;
        (Wire::read(d, a[0]), Wire::read(d, a[1]))
    }
}
impl Wire for (String, Vec<Node>) {
    fn write(&self, w: &mut Input) -> u64 {
        let a = [self.0.write(w), self.1.write(w)];
        w.row(185, 0, &a)
    }
    fn read(d: &Output, id: u64) -> Self {
        let a = d.fields(id, 185).1;
        (Wire::read(d, a[0]), Wire::read(d, a[1]))
    }
}
impl Input {
    pub fn component(&mut self, c: &Component) -> u32 {
        let mut fields = [u64::from(NONE); 21];
        fields[0] = c.name.write(self);
        fields[1] = c.props.write(self);
        fields[2] = c.injects.write(self);
        fields[3] = c.provides.write(self);
        fields[5] = c.states.write(self);
        fields[7] = c.derives.write(self);
        let resources = c
            .resources
            .iter()
            .map(|r| {
                let mut parts = [u64::from(NONE); 12];
                parts[2] = r.args.write(self);
                parts[6] = r.each.write(self);
                parts[7] = r.pages.write(self);
                parts[10] = r.gate.write(self);
                narrow(self.row(42, 0, &parts))
            })
            .collect();
        fields[8] = self.list(resources).into();
        fields[10] = c.actions.write(self);
        fields[16] = c.view.write(self);
        narrow(self.row(39, 0, &fields))
    }
    pub fn check(&self) -> Result<(), SyntaxError> {
        let id = match self.p[17] {
            0 => return Ok(()),
            51 => "type-duplicate-name",
            52 => "type-derive-cycle",
            53 => "syntax-derive-depth",
            54 => "syntax-derive-size",
            _ => panic!("unknown reply {:?}", self.p),
        };
        Err(SyntaxError {
            id,
            message: self.get(self.p[19]),
            span: self.get(self.p[18]),
        })
    }
}
impl Input {
    pub fn field(&self, id: u32, n: usize) -> u32 {
        narrow(self.cells[self.rows[id as usize * 4 + 2] as usize + n])
    }
    pub fn file(&mut self, file: &File) -> u32 {
        let mut fields = [u64::from(NONE); 29];
        let shapes = file
            .shapes
            .iter()
            .map(|s| {
                let v = s.name.write(self);
                narrow(self.row(33, 0, &[v]))
            })
            .collect();
        fields[5] = self.list(shapes).into();
        let components = file.components.iter().map(|c| self.component(c)).collect();
        fields[26] = self.list(components).into();
        narrow(self.row(20, 0, &fields))
    }
    pub fn writes(&mut self, file: &File) -> u32 {
        let writes = file
            .names
            .collection_writes()
            .map(|(s, _)| {
                let id = s.write(self);
                narrow(self.row(186, 0, &[id]))
            })
            .collect();
        self.list(writes)
    }
    pub fn errors(&self) -> Vec<SyntaxError> {
        self.get::<Vec<u32>>(self.p[22])
            .into_iter()
            .map(|row| {
                let key: String = self.get(self.field(row, 0));
                let id = match key.as_str() {
                    "syntax-call-size" => "syntax-call-size",
                    "syntax-call-cycle" => "syntax-call-cycle",
                    "syntax-call-target" => "syntax-call-target",
                    "syntax-collection-write-cycle" => "syntax-collection-write-cycle",
                    _ => panic!("{key}"),
                };
                SyntaxError {
                    id,
                    message: self.get(self.field(row, 1)),
                    span: self.get(self.field(row, 2)),
                }
            })
            .collect()
    }
    pub fn expanded(&self, f: &mut File) {
        let ids: Vec<u32> = self.get(self.field(self.p[16], 26));
        assert_eq!(ids.len(), f.components.len());
        for (c, id) in f.components.iter_mut().zip(ids) {
            c.actions = self.get(self.field(id, 10));
        }
    }
}
