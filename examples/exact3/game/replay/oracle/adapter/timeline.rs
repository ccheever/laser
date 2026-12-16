// Rust lends storage and holds the live typed objects. The K directory
// chooses insertion, replacement, release order and every object index.
struct Timeline<T> {
    tree: grbindings::ffi::GDTree,
    nodes: Vec<u64>,
    loans: Vec<Option<T>>,
}

impl<T> Timeline<T> {
    fn new() -> Self {
        Self {
            tree: grbindings::ffi::gd_tree(u32::MAX / 6).unwrap(),
            nodes: vec![],
            loans: vec![],
        }
    }
    fn len(&self) -> usize {
        self.tree.len as usize
    }
    fn find(&self, tick: u64, mode: u32) -> Option<(u64, &T)> {
        let slot = grbindings::ffi::gr_timeline_find(&self.tree, &self.nodes, tick, mode).unwrap();
        (slot.index != u32::MAX)
            .then(|| (slot.tick, self.loans[slot.index as usize].as_ref().unwrap()))
    }
    fn get(&self, tick: u64) -> Option<&T> {
        self.find(tick, 0).map(|(_, v)| v)
    }
    fn contains_key(&self, tick: u64) -> bool {
        self.get(tick).is_some()
    }
    fn predecessor(&self, tick: u64) -> Option<(u64, &T)> {
        self.find(tick, 1)
    }
    fn first_key_value(&self) -> Option<(u64, &T)> {
        self.find(0, 2)
    }
    fn change(&mut self, tick: u64, op: u32) -> bool {
        self.tree =
            grbindings::ffi::gr_timeline_change(&self.tree, &mut self.nodes, tick, op).unwrap();
        self.tree.found
    }
    fn insert(&mut self, tick: u64, value: T) -> Option<T> {
        self.change(tick, 0);
        if self.tree.code == 12 {
            self.nodes.resize(self.nodes.len() + 6, 0);
            self.loans.push(None);
            self.change(tick, 0);
        }
        assert_eq!(self.tree.code, 0);
        self.loans[self.tree.old as usize].replace(value)
    }
    fn set(&mut self, tick: u64, value: T) {
        self.insert(tick, value);
    }
    fn erase(&mut self, tick: u64) {
        if self.change(tick, 1) {
            self.loans[self.tree.old as usize] = None;
        }
    }
    fn retire(&mut self, tick: u64, op: u32) {
        while self.change(tick, op) {
            self.loans[self.tree.old as usize] = None;
        }
    }
    fn confirmed(&self, first: u64, through: u64) -> impl Iterator<Item = &T> {
        let mut pairs = vec![0; 2 * self.len()];
        let q =
            grbindings::ffi::gr_confirmed_rows(&self.tree, &self.nodes, first, through, &mut pairs)
                .unwrap();
        assert_eq!(q.code, 0);
        (0..q.old as usize).map(move |i| self.loans[pairs[2 * i + 1] as usize].as_ref().unwrap())
    }
    fn order(&self) -> Vec<u64> {
        let mut slots = vec![0; 2 * self.len()];
        let walk =
            grbindings::ffi::gd_walk(&self.tree, &self.nodes, &mut slots, false, 0, 0).unwrap();
        assert_eq!(walk.old, self.tree.len as u64);
        slots
    }
    fn iter(&self) -> impl Iterator<Item = (u64, &T)> {
        let slots = self.order();
        (0..slots.len()).step_by(2).map(move |i| {
            (
                slots[i],
                self.loans[slots[i + 1] as usize].as_ref().unwrap(),
            )
        })
    }
    #[cfg(all(test, debug_assertions))]
    fn values(&self) -> impl Iterator<Item = &T> {
        self.iter().map(|(_, value)| value)
    }
    fn for_each_mut(&mut self, mut f: impl FnMut(u64, &mut T)) {
        for pair in self.order().chunks_exact(2) {
            f(pair[0], self.loans[pair[1] as usize].as_mut().unwrap());
        }
    }
}
