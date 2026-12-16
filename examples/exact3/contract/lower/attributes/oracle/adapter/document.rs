// Scratch syntax adapter. The file stays immutably borrowed during
// projection. Identity matters even for guards with identical spans.
#![allow(unused_variables, unused_imports)]
use crate::{
    anatomy::*,
    members::{Deferred, Members, MembersLine, Splice},
    params::*,
    tool::*,
    *,
};
use std::collections::BTreeMap;
const NIL: u64 = u32::MAX as u64;
fn index(n: u64) -> u32 {
    n.try_into().unwrap()
}
fn size(n: usize) -> u32 {
    n.try_into().unwrap()
}

#[derive(Default)]
pub struct Input {
    cond: *const Expr,
    id: Option<u32>,
    pub rows: Vec<u32>,
    pub cells: Vec<u64>,
    pub ranges: Vec<u32>,
    pub edges: Vec<u32>,
    pub bytes: Vec<u8>,
    kinds: Vec<u8>,
}
pub fn borrow(file: &File, cond: &Expr) -> (Input, Vec<u8>, u32) {
    let mut doc = Input {
        cond,
        ..Default::default()
    };
    file.write(&mut doc);
    let id = doc.id.expect("condition outside authored file");
    let kinds = std::mem::take(&mut doc.kinds);
    (doc, kinds, id)
}
impl Input {
    fn row(&mut self, kind: u32, tag: u32, cells: &[u64]) -> u64 {
        let id = size(self.rows.len()) / 4;
        let start = size(self.cells.len());
        self.cells.extend(cells);
        self.rows.extend([kind, tag, start, size(self.cells.len())]);
        id.into()
    }
    fn range(&mut self, kind: u8, start: u32, end: u32) -> u64 {
        let id = size(self.ranges.len()) / 2;
        self.ranges.extend([start, end]);
        self.kinds.push(kind);
        id.into()
    }
    fn list(&mut self, ids: Vec<u32>) -> u64 {
        let start = size(self.edges.len());
        self.edges.extend(ids);
        self.range(1, start, size(self.edges.len()))
    }
}
trait Wire {
    fn write(&self, w: &mut Input) -> u64;
}
impl<T: Wire> Wire for Vec<T> {
    fn write(&self, w: &mut Input) -> u64 {
        let ids = self.iter().map(|v| index(v.write(w))).collect();
        w.list(ids)
    }
}
impl<T: Wire> Wire for Option<T> {
    fn write(&self, w: &mut Input) -> u64 {
        self.as_ref().map_or(NIL, |v| v.write(w))
    }
}
impl<T: Wire> Wire for Box<T> {
    fn write(&self, w: &mut Input) -> u64 {
        (**self).write(w)
    }
}
impl Wire for str {
    fn write(&self, w: &mut Input) -> u64 {
        let start = size(w.bytes.len());
        w.bytes.extend(self.as_bytes());
        w.range(0, start, size(w.bytes.len()))
    }
}
macro_rules! string {
 ($($t:ty),*) => { $(impl Wire for $t{
    fn write(&self,w:&mut Input)->u64{<str as Wire>::write(self,w)}
 })* };
}
string!(String, Box<str>, std::sync::Arc<str>, &'static str);
macro_rules! scalar {
 ($($t:ty),*) => { $(impl Wire for $t{
    fn write(&self,_:&mut Input)->u64{*self as u64}
 })* };
}
scalar!(u8, u16, u32, usize, bool);
impl Wire for i32 {
    fn write(&self, _: &mut Input) -> u64 {
        *self as u32 as u64
    }
}
impl Wire for f64 {
    fn write(&self, _: &mut Input) -> u64 {
        self.to_bits()
    }
}
impl Wire for std::num::NonZeroU32 {
    fn write(&self, _: &mut Input) -> u64 {
        self.get().into()
    }
}
impl Wire for [u16; 2] {
    fn write(&self, w: &mut Input) -> u64 {
        w.row(178, 0, &self.map(u64::from))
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
                self.expression.map_or(0, |x| x.get()),
            ]
            .map(u64::from),
        )
    }
}
// Same projection as syntax/normalize. The guard pass never consults
// legacy private name tables. The caller retains them on the File.
impl Wire for NameSpans {
    fn write(&self, w: &mut Input) -> u64 {
        let [a, b, c, d, empty] = [(); 5].map(|_| w.list(Vec::new()));
        let exprs = w.row(17, 0, &[empty]);
        let vn = self.vnext().map_or(NIL, |x| x.write(w));
        w.row(16, 0, &[a, b, c, d, exprs, NIL, vn])
    }
}
