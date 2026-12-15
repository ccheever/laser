struct OrderedNodes(Vec<u32>);
impl Default for OrderedNodes {
    fn default() -> Self {
        Self(vec![0])
    }
}
impl OrderedNodes {
    fn len(&self) -> usize {
        self.0[0] as usize
    }
    fn priority(&self) -> u32 {
        if self.len() == 0 {
            0
        } else {
            self.0[1]
        }
    }
    fn insert(&mut self, (priority, sequence): (i32, usize), node: NodeKey) {
        let d = [
            priority as u32,
            sequence.try_into().unwrap(),
            node.index,
            node.generation,
        ];
        loop {
            match flex_k::fx_layout_order(62, &d, &mut self.0).unwrap() {
                0 => return,
                u32::MAX => panic!("invalid ordered heap"),
                n => self.0.resize(n as usize, 0),
            }
        }
    }
    fn pop_first(&mut self) -> Option<((i32, usize), NodeKey)> {
        if flex_k::fx_layout_order(63, &[0; 4], &mut self.0).unwrap() != 0 {
            return None;
        }
        let a = 1 + 4 * self.len();
        Some((
            (self.0[a] as i32, self.0[a + 1] as usize),
            NodeKey {
                index: self.0[a + 2],
                generation: self.0[a + 3],
            },
        ))
    }
}
