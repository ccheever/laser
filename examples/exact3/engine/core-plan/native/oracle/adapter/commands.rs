// The host lends individual K rows and bounded windows of owned keys.
// All branch choices, split positions and duplicate decisions come from K.
pub struct CommandTargets {
    rows: Vec<[u64; 4]>,
    keys: Vec<String>,
}
impl Default for CommandTargets {
    fn default() -> Self {
        Self {
            rows: vec![[0; 4]],
            keys: Vec::new(),
        }
    }
}
impl CommandTargets {
    fn walk(&self, key: &[u8], split: &[u64; 3]) -> usize {
        let mut at = 0;
        loop {
            let row = &self.rows[at];
            let head = key
                .get(row[1] as usize)
                .map_or(&[][..], core::slice::from_ref);
            let next = k::cp_command_targets_next(row, head, split).unwrap();
            if next == 0 {
                return at;
            }
            at = next as usize;
        }
    }
    fn locate(&self, key: &[u8]) -> (usize, [u64; 3]) {
        let mut split = [0; 3];
        let at = self.walk(key, &split);
        let stored = self
            .keys
            .get(self.rows[at][2] as usize)
            .map_or(&[][..], |s| s.as_bytes());
        let mut incoming = key.chunks(65536);
        let mut saved = stored.chunks(65536);
        loop {
            let a = incoming.next().unwrap_or_default();
            let b = saved.next().unwrap_or_default();
            if a.is_empty() && b.is_empty() {
                break;
            }
            match k::cp_command_targets_compare(a, b, &mut split).unwrap() {
                0 => {}
                1 => break,
                _ => unreachable!(),
            }
        }
        (at, split)
    }
    pub fn record(&mut self, id: String, node: u32) {
        let (found, split) = self.locate(id.as_bytes());
        let at = if split[1] == 0 {
            found
        } else {
            self.walk(id.as_bytes(), &split)
        };
        let prev = self.rows[at];
        let fresh = self.rows.len() as u64;
        let mut leaf = [0; 4];
        self.rows.reserve(2);
        self.keys.reserve(1);
        match k::cp_command_targets_record(
            &mut self.rows[at],
            &split,
            self.keys.len() as u64,
            fresh,
            node,
            &mut leaf,
        )
        .unwrap()
        {
            0 => return,
            1 => {}
            2 => self.rows.extend([prev, leaf]),
            _ => unreachable!(),
        }
        self.keys.push(id);
    }
    pub fn resolve(&self, id: &str) -> Option<u32> {
        let (at, split) = self.locate(id.as_bytes());
        let v = k::cp_command_targets_resolve(&self.rows[at], &split).unwrap();
        (v >> 32 != 0).then_some(v as u32)
    }
    pub fn is_empty(&self) -> bool {
        k::cp_command_targets_is_empty(&self.rows[0]).unwrap()
    }
}
