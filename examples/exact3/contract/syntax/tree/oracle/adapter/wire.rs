// The boundary encodes postorder instructions, then decodes only the K store.
// Byte ranges and row offsets are allocated by cs_tree_load.
#[derive(Default)]
struct Input {
    ops: Vec<u32>,
    words: Vec<u64>,
    items: Vec<u32>,
    bytes: Vec<u8>,
    nr: u32,
    np: u32,
}
#[derive(Default)]
struct Output {
    rows: Vec<u32>,
    cells: Vec<u64>,
    ranges: Vec<u32>,
    edges: Vec<u32>,
    bytes: Vec<u8>,
}
impl Input {
    fn row(&mut self, kind: u32, tag: u32, cells: &[u64]) -> u64 {
        self.ops
            .extend([kind, tag, u32::try_from(cells.len()).unwrap()]);
        self.words.extend(cells);
        self.nr = self.nr.checked_add(1).unwrap();
        u64::from(self.nr - 1)
    }
    fn range(&mut self, kind: u32, n: usize) -> u64 {
        self.ops.extend([kind, 0, n.try_into().unwrap()]);
        self.np = self.np.checked_add(1).unwrap();
        u64::from(self.np - 1)
    }
}
impl Output {
    fn range(&self, id: u64) -> std::ops::Range<usize> {
        let i = id as usize * 2;
        self.ranges[i] as usize..self.ranges[i + 1] as usize
    }
    fn row(&self, id: u64, kind: u32) -> (u32, &[u64]) {
        let i = id as usize * 4;
        assert_eq!(self.rows[i], kind);
        (
            self.rows[i + 1],
            &self.cells[self.rows[i + 2] as usize..self.rows[i + 3] as usize],
        )
    }
}
trait Wire: Sized {
    fn write(&self, w: &mut Input) -> u64;
    fn read(d: &Output, id: u64) -> Self;
}
impl Wire for String {
    fn write(&self, w: &mut Input) -> u64 {
        w.bytes.extend(self.as_bytes());
        w.range(0, self.len())
    }
    fn read(d: &Output, id: u64) -> Self {
        String::from_utf8(d.bytes[d.range(id)].to_vec()).unwrap()
    }
}
impl<T: Wire> Wire for Vec<T> {
    fn write(&self, w: &mut Input) -> u64 {
        let items: Vec<u32> = self
            .iter()
            .map(|v| v.write(w).try_into().unwrap())
            .collect();
        w.items.extend(items);
        w.range(1, self.len())
    }
    fn read(d: &Output, id: u64) -> Self {
        d.edges[d.range(id)]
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
    fn write(&self, w: &mut Input) -> u64 {
        w.row(
            180,
            0,
            &[u64::from(
                u32::try_from(*self).expect("parent index exceeds u32"),
            )],
        )
    }
    fn read(d: &Output, id: u64) -> Self {
        d.row(id, 180).1[0] as usize
    }
}
