// The session retains K's index plus its Rust-facing payload projection.
// All slots and their traversal order come from web_assets_index.
#[derive(Clone, Default)]
pub(crate) struct Cache {
    text: Vec<u8>,
    table: Vec<u32>,
    payload: Vec<(String, Fingerprint)>,
}

fn cache_entry(entry: &(String, Fingerprint)) -> (&String, &Fingerprint) {
    (&entry.0, &entry.1)
}

impl Cache {
    pub(crate) fn is_empty(&self) -> bool {
        self.table.is_empty()
    }
    fn publish(pool: String, names: &[u32], mut draft: Vec<Option<(String, Fingerprint)>>) -> Self {
        let text = pool.into_bytes();
        let mut table = vec![0; draft.len() * 3];
        let count = k::web_assets_index(&text, names, &mut table).unwrap();
        assert_eq!(count, draft.len() as i64);
        let payload = table
            .chunks_exact(3)
            .map(|r| draft[r[2] as usize - 1].take().unwrap())
            .collect();
        Self {
            text,
            table,
            payload,
        }
    }
    fn position(&self, name: &str) -> Option<usize> {
        usize::try_from(k::web_assets_lookup(&self.text, &self.table, name.as_bytes()).unwrap())
            .unwrap()
            .checked_sub(1)
    }
    fn get(&self, name: &str) -> Option<&Fingerprint> {
        Some(&self.payload[self.position(name)?].1)
    }
    #[cfg(test)]
    pub(crate) fn get_mut(&mut self, name: &str) -> Option<&mut Fingerprint> {
        let i = self.position(name)?;
        Some(&mut self.payload[i].1)
    }
    pub(crate) fn keys(&self) -> impl Iterator<Item = &String> {
        self.payload.iter().map(|(key, _)| key)
    }
    pub(crate) fn values_mut(&mut self) -> impl Iterator<Item = &mut Fingerprint> {
        self.payload.iter_mut().map(|(_, fp)| fp)
    }
    fn iter(&self) -> impl Iterator<Item = (&String, &Fingerprint)> {
        self.into_iter()
    }
}

impl<'a> IntoIterator for &'a Cache {
    type Item = (&'a String, &'a Fingerprint);
    type IntoIter = std::iter::Map<
        std::slice::Iter<'a, (String, Fingerprint)>,
        fn(&'a (String, Fingerprint)) -> Self::Item,
    >;
    fn into_iter(self) -> Self::IntoIter {
        self.payload.iter().map(cache_entry)
    }
}
