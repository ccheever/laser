// Observation only. Store an opaque identity beside each value in the
// original hashbrown table. Do not retain references, hash raw addresses,
// or rely on a process-global allocation order. Zero denotes a probe miss.
use crate::la_trace::{store, StoreId};
use core::{
    borrow::Borrow,
    hash::{BuildHasher, Hash},
    ops::Index,
};
type Builder = hashbrown::DefaultHashBuilder;

#[derive(Debug)]
pub struct HashMap<K, V, S = Builder> {
    inner: hashbrown::HashMap<K, (V, u32), S>,
    owner: StoreId,
    last: u32,
}
impl<K: Clone, V: Clone, S: Clone> Clone for HashMap<K, V, S> {
    fn clone(&self) -> Self {
        let copy = Self {
            inner: self.inner.clone(),
            owner: StoreId::default(),
            last: self.last,
        };
        let mut ids: Vec<_> = self.inner.values().map(|(_, id)| *id).collect();
        ids.sort_unstable();
        for id in ids {
            store(&copy.owner, 41, id as u128);
        }
        copy
    }
}
impl<K, V> HashMap<K, V> {
    pub fn new() -> Self {
        Self::default()
    }
}
impl<K, V, S: Default> Default for HashMap<K, V, S> {
    fn default() -> Self {
        Self::with_hasher(S::default())
    }
}
impl<K, V, S> HashMap<K, V, S> {
    pub fn with_hasher(build: S) -> Self {
        Self {
            inner: hashbrown::HashMap::with_hasher(build),
            owner: StoreId::default(),
            last: 0,
        }
    }
    pub fn len(&self) -> usize {
        store(&self.owner, 54, 0);
        self.inner.len()
    }
    pub fn is_empty(&self) -> bool {
        store(&self.owner, 47, 0);
        self.inner.is_empty()
    }
    pub fn keys(&self) -> impl Iterator<Item = &K> {
        store(&self.owner, 48, 0);
        self.inner.keys()
    }
    pub fn values(&self) -> impl Iterator<Item = &V> {
        store(&self.owner, 48, 0);
        self.inner.values().map(|(value, _)| value)
    }
}
impl<K: Hash + Eq, V, S: BuildHasher> HashMap<K, V, S> {
    pub fn get_key_value<Q: Hash + Eq + ?Sized>(&self, key: &Q) -> Option<(&K, &V)>
    where
        K: Borrow<Q>,
    {
        let answer = self.inner.get_key_value(key);
        store(
            &self.owner,
            42,
            answer.map_or(0, |(_, (_, id))| *id as u128),
        );
        answer.map(|(key, (value, _))| (key, value))
    }
    pub fn get<Q: Hash + Eq + ?Sized>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
    {
        self.get_key_value(key).map(|(_, v)| v)
    }
    pub fn contains_key<Q: Hash + Eq + ?Sized>(&self, key: &Q) -> bool
    where
        K: Borrow<Q>,
    {
        let answer = self.inner.get(key);
        store(&self.owner, 43, answer.map_or(0, |(_, id)| *id as u128));
        answer.is_some()
    }
    pub fn get_mut<Q: Hash + Eq + ?Sized>(&mut self, key: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
    {
        let answer = self.inner.get_mut(key);
        store(
            &self.owner,
            50,
            answer.as_ref().map_or(0, |(_, id)| *id as u128),
        );
        answer.map(|(v, _)| v)
    }
    pub fn remove<Q: Hash + Eq + ?Sized>(&mut self, key: &Q) -> Option<V>
    where
        K: Borrow<Q>,
    {
        let answer = self.inner.remove(key);
        store(
            &self.owner,
            44,
            answer.as_ref().map_or(0, |(_, id)| *id as u128),
        );
        answer.map(|(v, _)| v)
    }
    pub fn insert(&mut self, key: K, value: V) -> Option<V>
    where
        K: Hash + Eq,
    {
        use hashbrown::hash_map::Entry;
        let (id, old) = match self.inner.entry(key) {
            Entry::Occupied(mut found) => {
                let id = found.get().1;
                (id, Some(found.insert((value, id)).0))
            }
            Entry::Vacant(slot) => {
                self.last += 1;
                slot.insert((value, self.last));
                (self.last, None)
            }
        };
        store(&self.owner, 41, id as u128);
        old
    }
    pub fn entry(&mut self, key: K) -> ObservedEntry<'_, K, V, S>
    where
        K: Hash + Eq,
    {
        ObservedEntry(self, key)
    }
}
pub struct ObservedEntry<'a, K, V, S>(&'a mut HashMap<K, V, S>, K);
impl<'a, K: Hash + Eq, V, S: BuildHasher> ObservedEntry<'a, K, V, S> {
    fn record(self, tag: u32, make: impl FnOnce() -> V) -> &'a mut V {
        let ObservedEntry(map, key) = self;
        let (value, id) = map.inner.entry(key).or_insert_with(|| {
            map.last += 1;
            (make(), map.last)
        });
        store(&map.owner, tag, *id as u128);
        value
    }
    pub fn or_insert_with(self, make: impl FnOnce() -> V) -> &'a mut V {
        self.record(45, make)
    }
    pub fn or_default(self) -> &'a mut V
    where
        V: Default,
    {
        self.record(46, V::default)
    }
}
impl<K: Borrow<Q> + Hash + Eq, Q: Hash + Eq + ?Sized, V, S: BuildHasher> Index<&Q>
    for HashMap<K, V, S>
{
    type Output = V;
    fn index(&self, key: &Q) -> &V {
        self.get(key).unwrap()
    }
}
impl<K: Hash + Eq, V: PartialEq, S: BuildHasher> PartialEq for HashMap<K, V, S> {
    fn eq(&self, other: &Self) -> bool {
        self.inner.len() == other.inner.len()
            && self
                .inner
                .iter()
                .all(|(k, (v, _))| other.inner.get(k).is_some_and(|(o, _)| o == v))
    }
}
impl<K: Eq + Hash, V: Eq, S: BuildHasher> Eq for HashMap<K, V, S> {}
impl<K, V, S> IntoIterator for HashMap<K, V, S> {
    type Item = (K, V);
    type IntoIter =
        core::iter::Map<hashbrown::hash_map::IntoIter<K, (V, u32)>, fn((K, (V, u32))) -> (K, V)>;
    fn into_iter(self) -> Self::IntoIter {
        store(&self.owner, 48, 0);
        self.inner.into_iter().map(|(k, (v, _))| (k, v))
    }
}

pub struct HashSet<K> {
    set: hashbrown::HashSet<K>,
    inner: hashbrown::HashMap<K, u32>,
    owner: StoreId,
}
impl<K: Hash + Eq + Copy> HashSet<K> {
    pub fn new() -> Self {
        Self {
            inner: hashbrown::HashMap::new(),
            set: hashbrown::HashSet::new(),
            owner: StoreId::default(),
        }
    }
    pub fn insert(&mut self, key: K) -> bool {
        let next = self.inner.len() as u32 + 1;
        let id = *self.inner.entry(key).or_insert(next);
        store(&self.owner, 49, id as u128);
        let inserted = self.set.insert(key);
        assert_eq!(inserted, id == next);
        inserted
    }
}
