// Rust clients require stable references to the public Input payloads.
// K owns the key storage, ordering, replacement and rank lookup.
pub(crate) struct Inputs {
    index: Vec<u64>,
    text: Vec<u8>,
    values: Vec<(String, Input)>,
}
impl Inputs {
    pub(crate) fn new() -> Self {
        Self {
            index: vec![0; 2],
            text: vec![],
            values: vec![],
        }
    }
    pub(crate) fn get(&self, key: &str) -> Option<&Input> {
        let rank =
            crate::inventory::lo_inventory_find_input(key.as_bytes(), &self.text, &self.index)
                .unwrap();
        assert_ne!(rank, u64::MAX);
        (rank >> 32 == 1).then(|| &self.values[rank as u32 as usize].1)
    }
    pub(crate) fn contains_key(&self, key: &str) -> bool {
        self.get(key).is_some()
    }
    pub(crate) fn insert(&mut self, key: String, value: Input) -> Option<Input> {
        self.index.resize(self.values.len() + 3, 0);
        self.text.resize(
            (self.index[1] as usize + key.len()).min(u32::MAX as usize),
            0,
        );
        let rank = crate::inventory::lo_inventory_insert_input(
            key.as_bytes(),
            &mut self.text,
            &mut self.index,
        )
        .unwrap();
        let pos = rank as u32 as usize;
        match rank >> 32 {
            0 => {
                self.values.insert(pos, (key, value));
                None
            }
            1 => Some(std::mem::replace(&mut self.values[pos].1, value)),
            _ => panic!("input index storage exhausted"),
        }
    }
    pub(crate) fn iter(&self) -> impl ExactSizeIterator<Item = (&String, &Input)> {
        self.values.iter().map(|(k, v)| (k, v))
    }
    pub(crate) fn keys(&self) -> impl ExactSizeIterator<Item = &String> {
        self.values.iter().map(|(k, _)| k)
    }
    pub(crate) fn values(&self) -> impl ExactSizeIterator<Item = &Input> {
        self.values.iter().map(|(_, v)| v)
    }
    #[cfg(test)]
    pub(crate) fn iter_mut(&mut self) -> impl Iterator<Item = (&String, &mut Input)> {
        self.values.iter_mut().map(|(k, v)| (&*k, v))
    }
    #[cfg(test)]
    pub(crate) fn retain(&mut self, mut keep: impl FnMut(&String, &mut Input) -> bool) {
        let mut next = Self::new();
        for (k, mut v) in self.values.drain(..) {
            if keep(&k, &mut v) {
                next.insert(k, v);
            }
        }
        *self = next;
    }
}
impl<'a> IntoIterator for &'a Inputs {
    type Item = (&'a String, &'a Input);
    type IntoIter = std::iter::Map<
        std::slice::Iter<'a, (String, Input)>,
        fn(&'a (String, Input)) -> Self::Item,
    >;
    fn into_iter(self) -> Self::IntoIter {
        self.values.iter().map(|(k, v)| (k, v))
    }
}
impl std::ops::Index<&str> for Inputs {
    type Output = Input;
    fn index(&self, k: &str) -> &Input {
        self.get(k).unwrap()
    }
}
impl FromIterator<(String, Input)> for Inputs {
    fn from_iter<I: IntoIterator<Item = (String, Input)>>(it: I) -> Self {
        let mut out = Self::new();
        for (k, v) in it {
            out.insert(k, v);
        }
        out
    }
}
impl<const N: usize> From<[(String, Input); N]> for Inputs {
    fn from(it: [(String, Input); N]) -> Self {
        it.into_iter().collect()
    }
}
