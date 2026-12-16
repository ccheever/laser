// Rust supplies initialized backing allocations and lends one view.
// The K set owns its size, ranks, shifts, merge cursor and growth request.
pub struct Members(Vec<u32>);

impl Default for Members {
    fn default() -> Self {
        let mut result = Self(vec![0]);
        result.clear();
        result
    }
}

impl Members {
    fn change(&mut self, op: u32, id: u32) -> bool {
        loop {
            match k::ah_session_edit(&mut self.0, op, id).unwrap() {
                0 => return false,
                1 => return true,
                u64::MAX => panic!("invalid node set"),
                need => self.0.resize((need >> 32) as usize, 0),
            }
        }
    }
    pub fn clear(&mut self) {
        self.change(0, 0);
    }
    pub fn insert(&mut self, id: u32) -> bool {
        self.change(1, id)
    }
    pub fn remove(&mut self, id: &u32) -> bool {
        self.change(2, *id)
    }
    pub fn contains(&self, id: &u32) -> bool {
        k::ah_session_member(&self.0, *id, false).unwrap()
    }
    pub fn is_empty(&self) -> bool {
        k::ah_session_member(&self.0, 0, true).unwrap()
    }
    pub fn iter(&self) -> impl Iterator<Item = u32> + '_ {
        self.merge(self, false)
    }
    pub fn merge<'a>(
        &'a self,
        other: &'a Self,
        difference: bool,
    ) -> impl Iterator<Item = u32> + 'a {
        let mut cursor = [0; 2];
        std::iter::from_fn(move || {
            match k::ah_session_next(&self.0, &other.0, &mut cursor, difference).unwrap() {
                u64::MAX => None,
                id => Some(id.try_into().unwrap()),
            }
        })
    }
}

impl FromIterator<u32> for Members {
    fn from_iter<I: IntoIterator<Item = u32>>(iter: I) -> Self {
        let mut result = Self::default();
        for id in iter {
            result.insert(id);
        }
        result
    }
}

impl PartialEq for Members {
    fn eq(&self, other: &Self) -> bool {
        self.merge(other, true).next().is_none()
    }
}

// The engine visits borrowed UTF-8 names. K keeps one byte pool plus
// key and offset banks. No String or map survives the visit.
pub struct Labels {
    header: [u32; 2],
    dir: Vec<u32>,
    locations: Vec<u32>,
    pool: Vec<u8>,
}

impl Default for Labels {
    fn default() -> Self {
        let mut map = Self {
            header: [0; 2],
            dir: vec![0],
            locations: Vec::new(),
            pool: Vec::new(),
        };
        assert!(k::ah_label_reset(&mut map.header, &mut map.dir).unwrap());
        map
    }
}

impl Labels {
    pub fn insert(&mut self, id: u32, text: &str) {
        let mut sizes = [0; 3];
        loop {
            match k::ah_label_put(
                &mut self.header,
                &mut self.dir,
                &mut self.locations,
                &mut self.pool,
                &mut sizes,
                id,
                text.as_bytes(),
            )
            .unwrap()
            {
                1 => return,
                2 => {
                    self.dir.resize(self.dir.len().max(sizes[0] as usize), 0);
                    self.locations
                        .resize(self.locations.len().max(sizes[1] as usize), 0);
                    self.pool.resize(self.pool.len().max(sizes[2] as usize), 0);
                }
                _ => panic!("invalid label loan"),
            }
        }
    }
    pub fn get(&self, id: &u32) -> Option<&str> {
        let range = k::ah_label_find(
            &self.header,
            &self.dir,
            &self.locations,
            self.pool.len().try_into().unwrap(),
            *id,
        )
        .unwrap();
        if range == u64::MAX {
            return None;
        }
        let start = (range >> 32) as usize;
        Some(std::str::from_utf8(&self.pool[start..start + range as u32 as usize]).unwrap())
    }
    #[cfg(test)]
    pub fn iter(&self) -> impl Iterator<Item = (&u32, &str)> {
        let count = k::ah_index_count(&self.dir).unwrap() as usize;
        self.dir[1..]
            .chunks_exact(2)
            .take(count)
            .map(move |row| (&row[0], self.get(&row[0]).unwrap()))
    }
}
