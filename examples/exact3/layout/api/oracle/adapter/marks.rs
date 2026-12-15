#[derive(Default)]
pub struct NodeMarks {
    backing: Vec<u64>,
}

impl NodeMarks {
    pub fn contains(&self, key: &NodeKey) -> bool {
        layout_k::la_mark_query(&self.backing, 11, key.index, key.generation).unwrap() != 0
    }
    pub fn len(&self) -> usize {
        layout_k::la_mark_query(&self.backing, 12, 0, 0).unwrap() as usize
    }
    pub fn is_empty(&self) -> bool {
        layout_k::la_mark_query(&self.backing, 13, 0, 0).unwrap() != 0
    }
    pub fn insert(&mut self, key: NodeKey) -> bool {
        loop {
            let code =
                layout_k::la_mark_change(&mut self.backing, 10, key.index, key.generation).unwrap();
            let reserve = (code >> 32) as usize;
            if reserve == 0 {
                assert!(code <= 1);
                return code != 0;
            }
            assert!(reserve > self.backing.len());
            self.backing.resize(reserve, 0);
        }
    }
    pub fn clear(&mut self) {
        let reply = layout_k::la_mark_change(&mut self.backing, 14, 0, 0).unwrap();
        self.backing.truncate((reply >> 32) as usize);
        self.backing.shrink_to_fit();
    }
    pub fn reclaim(&mut self, arena: &crate::FragmentArena) {
        let reply = layout_k::la_mark_change(&mut self.backing, 15, 0, 0).unwrap();
        let chunks = reply as u32;
        if chunks != 0 {
            let hold = std::mem::take(&mut self.backing);
            arena.retire_values((0..chunks).map(move |_| {
                let _ = &hold;
            }));
        } else {
            self.backing.truncate((reply >> 32) as usize);
            self.backing.shrink_to_fit();
        }
    }
}
