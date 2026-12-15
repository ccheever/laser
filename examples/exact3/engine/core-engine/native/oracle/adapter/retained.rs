// K owns all key order, membership, allocation and release decisions.
// Values here contain foreign Rust types and are opaque to the index.
#[derive(Clone)]
struct Rows<T> {
    index: Vec<u32>,
    values: Vec<Option<T>>,
}
impl<T> Default for Rows<T> {
    fn default() -> Self {
        Self {
            index: vec![0],
            values: vec![],
        }
    }
}
impl<T> Rows<T> {
    fn keys(&self) -> impl Iterator<Item = &u32> {
        self.index[1..]
            .chunks_exact(3)
            .take(self.index[0] as usize)
            .map(|row| &row[0])
    }
    fn iter(&self) -> impl Iterator<Item = (&u32, &T)> {
        self.index[1..]
            .chunks_exact(3)
            .take(self.index[0] as usize)
            .map(|row| (&row[0], self.values[row[1] as usize - 1].as_ref().unwrap()))
    }
    fn get(&self, node: &u32) -> Option<&T> {
        let slot = ce_native_abi::ce_native_find(&self.index, *node).unwrap();
        assert_ne!(slot, u32::MAX);
        let i = slot.checked_sub(1)?;
        self.values[i as usize].as_ref()
    }
    fn set(&mut self, node: u32, value: Option<T>) {
        loop {
            let res =
                ce_native_abi::ce_native_retain(&mut self.index, node, value.is_some()).unwrap();
            match res as u32 {
                0 => {
                    let slot = (res >> 32) as usize;
                    if slot != 0 {
                        self.values[slot - 1] = value
                    }
                    break;
                }
                1 => {
                    let size = 1 + 2 * self.values.len();
                    self.index.resize(1 + 3 * size, 0);
                    self.values.resize_with(size, || None);
                }
                _ => panic!("bad retained table"),
            }
        }
    }
    #[cfg(test)]
    fn insert(&mut self, node: u32, value: T) {
        self.set(node, Some(value))
    }
}
