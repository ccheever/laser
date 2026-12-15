use std::collections::{BTreeMap, HashMap};
const NIL: u32 = u32::MAX;
#[derive(Default)]
struct Store {
    rows: Vec<u32>,
    cells: Vec<u64>,
    ranges: Vec<u32>,
    edges: Vec<u32>,
    // Each entry in the converted map identifies its original Rust pair.
    pairs: HashMap<u32, usize>,
}
impl Store {
    fn row(&mut self, ty: u32, tag: u32, payload: &[u32]) -> u32 {
        let id = self.rows.len() as u32 / 4;
        let s = self.cells.len() as u32;
        self.cells.extend(payload.iter().map(|&v| u64::from(v)));
        self.rows.extend([ty, tag, s, self.cells.len() as u32]);
        id
    }
    fn field(&self, id: u32, i: usize) -> u32 {
        self.cells[self.rows[id as usize * 4 + 2] as usize + i] as u32
    }
    fn list(&mut self, ids: Vec<u32>) -> u32 {
        let id = self.ranges.len() as u32 / 2;
        self.ranges.push(self.edges.len() as u32);
        self.edges.extend(ids);
        self.ranges.push(self.edges.len() as u32);
        id
    }
    fn items(&self, id: u32) -> &[u32] {
        let i = id as usize * 2;
        &self.edges[self.ranges[i] as usize..self.ranges[i + 1] as usize]
    }
}
trait Wire {
    fn pack(&self, d: &mut Store) -> u32;
    fn apply(&mut self, d: &Store, id: u32);
}
impl<T: Wire> Wire for Vec<T> {
    fn pack(&self, d: &mut Store) -> u32 {
        let ids = self.iter().map(|v| v.pack(d)).collect();
        d.list(ids)
    }
    fn apply(&mut self, d: &Store, id: u32) {
        for (v, &item) in self.iter_mut().zip(d.items(id)) {
            v.apply(d, item)
        }
    }
}
impl<T: Wire> Wire for Box<T> {
    fn pack(&self, d: &mut Store) -> u32 {
        (**self).pack(d)
    }
    fn apply(&mut self, d: &Store, id: u32) {
        (**self).apply(d, id)
    }
}
impl<T: Wire> Wire for Option<T> {
    fn pack(&self, d: &mut Store) -> u32 {
        self.as_ref().map_or(NIL, |v| v.pack(d))
    }
    fn apply(&mut self, d: &Store, id: u32) {
        if let Some(v) = self {
            v.apply(d, id)
        }
    }
}
