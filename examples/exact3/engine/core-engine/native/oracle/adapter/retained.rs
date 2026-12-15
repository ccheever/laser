// These Rust buffers provide storage only. K packs, validates, indexes,
// relocates and discards their contents, including the child order.
#[derive(Default, Clone)]
struct Payload {
    row: [u32; 32],
    bytes: Vec<u8>,
    edges: Vec<u32>,
}

impl Payload {
    fn pack(op: u32, row: &[u32; 32], pool: &[u8], old: &[u32], children: &[u32]) -> Self {
        let mut result = Self {
            row: [0; 32],
            bytes: vec![0; pool.len().max(2)],
            edges: vec![0; old.len().max(children.len())],
        };
        loop {
            match ce_native_abi::ce_native_pack(
                op,
                row[0],
                row,
                pool,
                old,
                children,
                &mut result.row,
                &mut result.bytes,
                &mut result.edges,
            )
            .unwrap()
            {
                0 => break,
                1 => result
                    .bytes
                    .resize(result.bytes.len().checked_mul(2).unwrap(), 0),
                s => panic!("payload rejected {s}"),
            }
        }
        result.bytes.truncate(result.row[30] as usize);
        result.edges.truncate(result.row[31] as usize);
        result
    }
    fn attach(&self, p: &mut packet::Packet, at: usize, parts: bool) {
        let base = p.pool.len();
        let first = p.edges.len();
        if !packet::fits(base, self.bytes.len()) || !packet::fits(first, self.edges.len()) {
            p.overflow = true;
            return;
        }
        p.pool.resize(base + self.bytes.len(), 0);
        p.edges.resize(first + self.edges.len(), 0);
        assert_eq!(
            ce_native_abi::ce_native_attach(
                self.row[0],
                base as u32,
                first as u32,
                parts,
                &self.row,
                &self.bytes,
                &self.edges,
                &mut p.words[at..at + 32],
                &mut p.pool[base..],
                &mut p.edges[first..]
            )
            .unwrap(),
            0
        );
    }
}
#[derive(Clone)]
struct Rows {
    index: Vec<u32>,
    values: Vec<Payload>,
}
impl Default for Rows {
    fn default() -> Self {
        Self {
            index: vec![0],
            values: vec![],
        }
    }
}
impl Rows {
    fn keys(&self) -> impl Iterator<Item = &u32> {
        self.index[1..]
            .chunks_exact(3)
            .take(self.index[0] as usize)
            .map(|row| &row[0])
    }
    fn iter(&self) -> impl Iterator<Item = (&u32, &Payload)> {
        self.index[1..]
            .chunks_exact(3)
            .take(self.index[0] as usize)
            .map(|row| (&row[0], &self.values[row[1] as usize - 1]))
    }
    fn get(&self, node: u32) -> Option<&Payload> {
        let slot = ce_native_abi::ce_native_find(&self.index, node).unwrap();
        assert_ne!(slot, u32::MAX);
        Some(&self.values[slot.checked_sub(1)? as usize])
    }
    fn set(&mut self, node: u32, value: Option<Payload>) {
        loop {
            let row = value.as_ref().map_or(&[][..], |v| &v.row[..]);
            let res = ce_native_abi::ce_native_commit(&mut self.index, node, row).unwrap();
            let slot = (res >> 32) as usize;
            match res as u32 {
                0x80000000 => {
                    self.values[slot - 1] = value.unwrap();
                    return;
                }
                0 => {
                    if slot != 0 {
                        self.values[slot - 1] = Payload::default();
                    }
                    return;
                }
                1 => {
                    let n = 1 + 2 * self.values.len();
                    self.index.resize(1 + 3 * n, 0);
                    self.values.resize_with(n, Payload::default);
                }
                _ => panic!("bad native row"),
            }
        }
    }
    // The pinned unit fixture inserts DialogRoot directly.
    #[cfg(test)]
    fn insert(&mut self, node: u32, root: DialogRoot) {
        let mut p = packet::Packet::new(Default::default());
        let mut r = [0; 32];
        r[0] = node;
        r[7] = root.kind + 1;
        r[8] = root.id.as_ref().map_or(0, |s| s.with_str(|s| p.text(s)));
        r[9] = root.popover as u32;
        r[10] = root.label.as_ref().map_or(0, |s| p.text(s));
        r[11] = p.text(&root.detents);
        r[25] = root.commanded as u32;
        r[26] = root.closes;
        r[27] = root.grabber;
        self.set(node, Some(Payload::pack(2, &r, &p.pool, &[], &[])));
    }
}

#[derive(Clone)]
pub(super) struct NavUpdate {
    row: [u32; 32],
    pool: Vec<u8>,
    children: Option<Vec<u32>>,
}
#[derive(Default, Clone)]
pub(super) struct Navigation {
    nodes: Rows,
}

#[derive(Clone)]
pub(super) struct DialogEntry(Payload);
#[derive(Default, Clone)]
pub(super) struct Dialogs {
    #[cfg(test)]
    pub refuse_rebuild: bool,
    roots: Rows,
}
