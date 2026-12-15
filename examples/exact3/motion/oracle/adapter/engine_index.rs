//! Keys and values in the Rust types needed for borrowing in sibling modules.
//! Their order and lifetimes follow the edits in the K index.
use super::{k, Property};
pub(super) trait Key: Copy {
    fn parts(self) -> (u64, u32);
}
impl Key for u64 {
    fn parts(self) -> (u64, u32) {
        (self, 0)
    }
}
impl Key for (u64, Property) {
    fn parts(self) -> (u64, u32) {
        (self.0, self.1 as u32)
    }
}
pub(super) struct Table<K, V> {
    index: Vec<u64>,
    keys: Vec<K>,
    values: Vec<V>,
}
impl<K, V> Default for Table<K, V> {
    fn default() -> Self {
        Self {
            index: Vec::new(),
            keys: Vec::new(),
            values: Vec::new(),
        }
    }
}
impl<K: Key, V> Table<K, V> {
    fn find(&self, key: &K) -> Option<usize> {
        let (node, p) = key.parts();
        let r = k::motion_index_get(node, p, self.keys.len() as u32, &self.index).unwrap();
        (r >> 32 == 1).then_some(r as u32 as usize)
    }
    fn edit(&mut self, key: K, insert: bool) -> (u32, usize) {
        let (node, p) = key.parts();
        loop {
            let r = k::motion_index_edit(node, p, self.keys.len() as u32, insert, &mut self.index)
                .unwrap();
            let pos = r as u32 as usize;
            let tag = (r >> 32) as u32;
            if tag != 4 {
                return (tag, pos);
            }
            assert_ne!(pos, u32::MAX as usize);
            self.index.resize(2 * pos, 0);
            self.keys.reserve_exact(pos - self.keys.len());
            self.values.reserve_exact(pos - self.values.len());
        }
    }
    pub(super) fn insert(&mut self, key: K, value: V) -> Option<V> {
        match self.edit(key, true) {
            (1, i) => Some(std::mem::replace(&mut self.values[i], value)),
            (2, i) => {
                self.keys.insert(i, key);
                self.values.insert(i, value);
                None
            }
            _ => unreachable!(),
        }
    }
    pub(super) fn remove(&mut self, key: &K) -> Option<V> {
        match self.edit(*key, false) {
            (0, _) => None,
            (3, i) => {
                self.keys.remove(i);
                Some(self.values.remove(i))
            }
            _ => unreachable!(),
        }
    }
    pub(super) fn contains_key(&self, key: &K) -> bool {
        self.find(key).is_some()
    }
    pub(super) fn get(&self, key: &K) -> Option<&V> {
        self.find(key).map(|i| &self.values[i])
    }
    pub(super) fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        self.find(key).map(|i| &mut self.values[i])
    }
    pub(super) fn keys(&self) -> std::slice::Iter<'_, K> {
        self.keys.iter()
    }
    pub(super) fn values(&self) -> std::slice::Iter<'_, V> {
        self.values.iter()
    }
    pub(super) fn entry(&mut self, key: K) -> Entry<'_, K, V> {
        Entry(self, key)
    }
    pub(super) fn retain(&mut self, mut f: impl FnMut(&K, &mut V) -> bool) {
        let keep: Vec<_> = self
            .keys
            .iter()
            .zip(&mut self.values)
            .map(|(key, v)| f(key, v) as u8)
            .collect();
        let mut order = vec![0; keep.len()];
        let n = k::motion_index_retain(&keep, &mut self.index, &mut order).unwrap() as usize;
        for (i, &j) in order[..n].iter().enumerate() {
            self.keys.swap(i, j as usize);
            self.values.swap(i, j as usize);
        }
        self.keys.truncate(n);
        self.values.truncate(n);
    }
}
impl<K: Key, V> std::ops::Index<&K> for Table<K, V> {
    type Output = V;
    fn index(&self, key: &K) -> &V {
        self.get(key).expect("a published engine entry")
    }
}
pub(super) struct Entry<'a, K, V>(&'a mut Table<K, V>, K);
impl<'a, K: Key, V> Entry<'a, K, V> {
    pub(super) fn or_insert_with(self, make: impl FnOnce() -> V) -> &'a mut V {
        let Self(table, key) = self;
        let (tag, i) = table.edit(key, true);
        if tag == 2 {
            table.keys.insert(i, key);
            table.values.insert(i, make());
        }
        &mut table.values[i]
    }
    pub(super) fn or_default(self) -> &'a mut V
    where
        V: Default,
    {
        self.or_insert_with(V::default)
    }
}
pub(super) struct Set<K>(Table<K, ()>);
impl<K> Default for Set<K> {
    fn default() -> Self {
        Self(Table::default())
    }
}
impl<K: Key> Set<K> {
    pub(super) fn iter(&self) -> std::slice::Iter<'_, K> {
        self.0.keys()
    }
    pub(super) fn insert(&mut self, key: K) -> bool {
        self.0.insert(key, ()).is_none()
    }
    pub(super) fn remove(&mut self, key: &K) -> bool {
        self.0.remove(key).is_some()
    }
    pub(super) fn contains(&self, key: &K) -> bool {
        self.0.contains_key(key)
    }
    pub(super) fn len(&self) -> usize {
        self.0.keys.len()
    }
    pub(super) fn is_empty(&self) -> bool {
        self.0.keys.is_empty()
    }
    pub(super) fn has_node(&self, node: u64) -> bool {
        k::motion_index_node(node, self.len() as u32, &self.0.index)
            .unwrap()
            .count
            != 0
    }
    pub(super) fn remove_node(&mut self, node: u64) {
        let span = k::motion_index_remove_node(node, self.len() as u32, &mut self.0.index).unwrap();
        let range = span.first as usize..(span.first + span.count) as usize;
        self.0.keys.drain(range.clone());
        self.0.values.drain(range);
    }
    pub(super) fn retain(&mut self, mut f: impl FnMut(&K) -> bool) {
        self.0.retain(|k, _| f(k))
    }
    pub(super) fn trim(&mut self) {
        let capacity = (self.0.index.len() / 2) as u32;
        let size = k::motion_engine_slots_trim(self.len() as u32, capacity).unwrap();
        if size != capacity {
            self.0.index.truncate(2 * size as usize);
            self.0.index.shrink_to_fit();
            self.0.keys.shrink_to_fit();
        }
    }
}
impl<K> IntoIterator for Set<K> {
    type Item = K;
    type IntoIter = std::vec::IntoIter<K>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.keys.into_iter()
    }
}
impl<'a, K> IntoIterator for &'a Set<K> {
    type Item = &'a K;
    type IntoIter = std::slice::Iter<'a, K>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.keys.iter()
    }
}
impl<K: std::fmt::Debug, V: std::fmt::Debug> std::fmt::Debug for Table<K, V> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_map()
            .entries(self.keys.iter().zip(&self.values))
            .finish()
    }
}
impl<K: std::fmt::Debug> std::fmt::Debug for Set<K> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_set().entries(&self.0.keys).finish()
    }
}
