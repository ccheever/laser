// The shared K directories choose ranks, required lengths and publication.
// Rust lends backing memory and converts views to the types of the consumers.
impl Rows {
    pub fn is_empty(&self) -> bool {
        k::ah_index_count(&self.dir).unwrap() == 0
    }

    pub fn remove(&mut self, id: &u32) {
        self.set(*id, None)
    }
}

#[derive(Default)]
pub struct Roots(Rows);

impl Roots {
    pub fn publish(&mut self, ids: &[u32]) {
        self.0.replace(0, ids);
    }
}

impl std::ops::Deref for Roots {
    type Target = [u32];

    fn deref(&self) -> &[u32] {
        self.0.get(0).unwrap_or_default()
    }
}

impl<'a> IntoIterator for &'a Roots {
    type Item = &'a u32;
    type IntoIter = std::slice::Iter<'a, u32>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[derive(Default)]
pub struct Visits {
    count: [u32; 1],
    data: Vec<u64>,
}

impl Visits {
    pub fn publish(&mut self, ids: &[u64]) {
        loop {
            let n = k::ah_popped_publish(&mut self.count, &mut self.data, ids).unwrap();
            if n == 0 {
                return;
            }
            self.data.resize(u32::try_from(n).unwrap() as usize, 0);
        }
    }

    pub fn clear(&mut self) {
        self.publish(&[]);
    }
}

impl std::ops::Deref for Visits {
    type Target = [u64];

    fn deref(&self) -> &[u64] {
        let n = k::ah_popped_view(self.count[0], self.data.len().try_into().unwrap(), 0).unwrap();
        &self.data[..n as usize]
    }
}

#[derive(Default)]
pub struct Generations(Rows);

impl Generations {
    pub fn insert(&mut self, id: u32, generation: u32) {
        self.0.replace(id, &[generation]);
    }

    pub fn get(&self, id: &u32) -> Option<&u32> {
        self.0.get(*id).map(|words| &words[0])
    }
}

#[derive(Default)]
pub struct Children(Rows);

impl Children {
    pub fn get(&self, id: &u32) -> Option<&[u32]> {
        self.0.get(*id)
    }
}

#[derive(Default)]
pub struct Scrollables(Rows);

impl Scrollables {
    pub fn insert(&mut self, id: u32) {
        self.0.replace(id, &[]);
    }

    pub fn iter(&self) -> impl Iterator<Item = u32> + '_ {
        let n = k::ah_index_count(&self.0.dir).unwrap();
        (0..n).map(|i| k::ah_index_key(&self.0.dir, i).unwrap().try_into().unwrap())
    }
}
