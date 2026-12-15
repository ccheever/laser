// The K tree owns key comparison, links, rotations, slot selection and
// release. Rust keeps the payload in place for the duration of each loan.
struct Index<T> {
    tree: k::GDTree,
    nodes: Vec<u64>,
    values: Vec<Option<T>>,
}
impl<T> Default for Index<T> {
    fn default() -> Self {
        Self {
            tree: k::rc_index_new().unwrap(),
            nodes: Vec::new(),
            values: Vec::new(),
        }
    }
}
impl<T> Index<T> {
    fn locate(&self, key: u32, first: bool) -> Option<(u32, usize)> {
        let at = k::rc_index_read(&self.tree, &self.nodes, key, first).unwrap();
        (at != u64::MAX).then_some(((at >> 32) as u32, at as u32 as usize))
    }
    fn get(&self, key: u32) -> Option<&T> {
        let (_, offset) = self.locate(key, false)?;
        self.values[offset].as_ref()
    }
    fn get_mut(&mut self, key: u32) -> Option<&mut T> {
        let (_, offset) = self.locate(key, false)?;
        self.values[offset].as_mut()
    }
    fn first_key_value(&self) -> Option<(u32, &T)> {
        let (key, offset) = self.locate(0, true)?;
        Some((key, self.values[offset].as_ref().unwrap()))
    }
    fn set(&mut self, key: u32, value: T) {
        let grant = k::rc_index_need(&self.tree).unwrap();
        assert_ne!(grant, u64::MAX);
        self.nodes.resize((grant >> 32) as usize, 0);
        self.values.resize_with(grant as u32 as usize, || None);
        self.tree = k::rc_index_edit(&self.tree, &mut self.nodes, key, true).unwrap();
        assert_eq!(self.tree.code, 0);
        self.values[self.tree.old as usize] = Some(value);
    }
    fn erase(&mut self, key: u32) {
        self.tree = k::rc_index_edit(&self.tree, &mut self.nodes, key, false).unwrap();
        assert_eq!(self.tree.code, 0);
        if self.tree.found {
            self.values[self.tree.old as usize] = None;
        }
    }
}
