pub(crate) struct Rows {
    dir: Vec<u32>,
    words: Vec<u32>,
}

impl Default for Rows {
    fn default() -> Self {
        Self {
            dir: vec![0],
            words: Vec::new(),
        }
    }
}

impl Rows {
    pub(crate) fn clear(&mut self) {
        assert!(k::ah_index_reset(&mut self.dir).unwrap());
    }
    pub(crate) fn is_empty(&self) -> bool {
        k::ah_index_count(&self.dir).unwrap() == 0
    }
    fn get(&self, id: &u32) -> Option<&[u32]> {
        let span = k::ah_index_get(&self.dir, self.words.len().try_into().unwrap(), *id).unwrap();
        if span == u64::MAX {
            return None;
        }
        let start = (span >> 32) as usize;
        Some(&self.words[start..start + span as u32 as usize])
    }
    fn put(&mut self, id: u32, value: &[u32]) -> bool {
        loop {
            let size = k::ah_retained_update(&mut self.dir, &mut self.words, id, value).unwrap();
            match size {
                0 => return false,
                1 => return true,
                u64::MAX => panic!("retained row too long"),
                _ => {
                    self.dir
                        .resize(self.dir.len().max((size >> 32) as usize), 0);
                    self.words
                        .resize(self.words.len().max(size as u32 as usize), 0);
                }
            }
        }
    }
    fn remove(&mut self, id: &u32) -> bool {
        let before = k::ah_index_count(&self.dir).unwrap();
        assert_eq!(
            k::ah_index_set(&mut self.dir, &mut self.words, *id, &[], true).unwrap(),
            0
        );
        k::ah_index_count(&self.dir).unwrap() != before
    }
    fn insert(&mut self, id: u32) -> bool {
        self.put(id, &[])
    }
    pub(crate) fn contains(&self, id: &u32) -> bool {
        self.get(id).is_some()
    }
}

#[derive(Default)]
pub(crate) struct Generations(Rows);
impl Generations {
    pub(crate) fn clear(&mut self) {
        self.0.clear();
    }
    fn get(&self, id: &u32) -> Option<&u32> {
        self.0.get(id).map(|value| &value[0])
    }
    fn insert(&mut self, id: u32, generation: u32) {
        self.0.put(id, &[generation]);
    }
    fn remove(&mut self, id: &u32) {
        self.0.remove(id);
    }
    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[derive(Default)]
pub(crate) struct Roots(Rows);
impl std::ops::Deref for Roots {
    type Target = [u32];
    fn deref(&self) -> &[u32] {
        self.0.get(&0).unwrap_or_default()
    }
}

pub(crate) struct Labels {
    state: [u32; 2],
    dir: Vec<u32>,
    locations: Vec<u32>,
    bytes: Vec<u8>,
}
impl Default for Labels {
    fn default() -> Self {
        let mut labels = Self {
            state: [0; 2],
            dir: vec![0],
            locations: Vec::new(),
            bytes: Vec::new(),
        };
        assert!(k::ah_label_reset(&mut labels.state, &mut labels.dir).unwrap());
        labels
    }
}
impl Labels {
    pub(crate) fn get(&self, id: &u32) -> Option<&str> {
        let range = k::ah_label_find(
            &self.state,
            &self.dir,
            &self.locations,
            self.bytes.len().try_into().unwrap(),
            *id,
        )
        .unwrap();
        if range == u64::MAX {
            return None;
        }
        let at = (range >> 32) as usize;
        Some(std::str::from_utf8(&self.bytes[at..at + range as u32 as usize]).unwrap())
    }
    fn put(&mut self, id: u32, name: &str) {
        loop {
            let mut size = [0; 3];
            match k::ah_label_put(
                &mut self.state,
                &mut self.dir,
                &mut self.locations,
                &mut self.bytes,
                &mut size,
                id,
                name.as_bytes(),
            )
            .unwrap()
            {
                1 => return,
                2 => {
                    self.dir.resize(self.dir.len().max(size[0] as usize), 0);
                    self.locations
                        .resize(self.locations.len().max(size[1] as usize), 0);
                    self.bytes.resize(self.bytes.len().max(size[2] as usize), 0);
                }
                _ => panic!("identifier too long"),
            }
        }
    }
    #[cfg(test)]
    pub(crate) fn iter(&self) -> impl Iterator<Item = (&u32, &str)> {
        self.dir[1..]
            .chunks_exact(2)
            .take(k::ah_index_count(&self.dir).unwrap() as usize)
            .map(|r| (&r[0], self.get(&r[0]).unwrap()))
    }
}

fn root_prefix(rev: &Revision) -> &[u32] {
    let n = k::ah_delta_root_count(
        rev.header.roots as u32,
        rev.children.len().try_into().unwrap(),
    )
    .unwrap();
    &rev.children[..n as usize]
}

fn moved_children(st: &Session, previous: &[u32], children: &[u32], moved: &mut Vec<u32>) {
    let rows = move_loan(st, children);
    let mut order = vec![0; previous.len()];
    let mut dst = vec![0; children.len()];
    let n = k::ah_delta_moves(previous, &rows, &mut order, &mut dst).unwrap();
    moved.extend_from_slice(&dst[..n as usize]);
}

impl Rows {
    fn scan(&self, other: &Self, exclusive: bool) -> Vec<u32> {
        let n = k::ah_index_count(&self.dir).unwrap() as usize;
        let m = k::ah_index_count(&other.dir).unwrap() as usize;
        let mut ids = vec![0; n + m];
        let count = k::ah_delta_set_scan(&self.dir, &other.dir, exclusive, &mut ids).unwrap();
        assert_ne!(count, u32::MAX);
        ids.truncate(count as usize);
        ids
    }
    fn keys(&self) -> Vec<u32> {
        self.scan(&Rows::default(), false)
    }
}
impl FromIterator<u32> for Rows {
    fn from_iter<I: IntoIterator<Item = u32>>(iter: I) -> Self {
        let mut values = Rows::default();
        for id in iter {
            values.insert(id);
        }
        values
    }
}
