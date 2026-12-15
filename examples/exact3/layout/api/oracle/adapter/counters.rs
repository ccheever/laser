#[derive(Default)]
pub struct HeldCounts {
    meta: Vec<u64>,
    pool: Vec<u64>,
}

impl HeldCounts {
    fn change(&mut self, op: u32, node: u64) -> Option<u32> {
        loop {
            let mut answer = [0; 3];
            let code =
                layout_k::la_counter_change(&mut self.meta, &mut self.pool, op, node, &mut answer)
                    .unwrap();
            let size = answer[0] as usize;
            match code {
                0 => {
                    if answer[1] != 0 {
                        self.meta.truncate(answer[1] as usize);
                        self.meta.shrink_to_fit();
                    }
                    if let Some(size) = token(answer[2]) {
                        self.pool.truncate(size);
                        self.pool.shrink_to_fit();
                    }
                    return token(answer[0]).map(|count| count as u32);
                }
                1 => self.meta.resize(size, 0),
                2 => self.pool.resize(size, 0),
                _ => panic!("K count limit"),
            }
        }
    }
    pub fn add(&mut self, node: NodeKey) {
        self.change(20, node.slot() as u64);
    }
    pub fn subtract(&mut self, node: NodeKey) {
        self.change(23, node.slot() as u64);
    }
    pub fn pop(&mut self) -> Option<u32> {
        self.change(26, 0)
    }
    pub fn contains_key(&self, node: &NodeKey) -> bool {
        layout_k::la_table_read(&self.meta, &self.pool, 33, node.slot() as u64, 0).unwrap() != 0
    }
    pub fn nodes(&self) -> impl Iterator<Item = (NodeKey, u32)> + '_ {
        let mut cursor = [0; 3];
        core::iter::from_fn(move || {
            let n = token(layout_k::la_pages_nodes(&self.meta, &self.pool, &mut cursor).unwrap())?;
            Some((
                NodeKey {
                    index: cursor[1] as u32,
                    generation: cursor[2] as u32,
                },
                n as u32,
            ))
        })
    }
}
