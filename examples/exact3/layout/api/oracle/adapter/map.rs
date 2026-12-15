// Rust supplies Hash and Eq for T, moves typed values and lends storage.
// K owns bucket selection, collision walks, allocation, edits and cursors.
use alloc::vec::Vec;
use core::{
    borrow::Borrow,
    cell::RefCell,
    hash::{BuildHasher, BuildHasherDefault, Hash},
    ops::Index,
};
type Builder = BuildHasherDefault<DefaultHasher>;

#[derive(Debug, Clone)]
pub struct HashMap<K, V, S = Builder> {
    buckets: RefCell<Vec<u64>>,
    meta: Vec<u64>,
    entries: Vec<Option<(K, V)>>,
    build: S,
}
impl<K, V, S: Default> Default for HashMap<K, V, S> {
    fn default() -> Self {
        Self::with_hasher(S::default())
    }
}
impl<K, V> HashMap<K, V> {
    pub fn new() -> Self {
        Self::default()
    }
}
impl<K, V, S> HashMap<K, V, S> {
    pub fn with_hasher(build: S) -> Self {
        Self {
            buckets: RefCell::new(Vec::new()),
            meta: Vec::new(),
            entries: Vec::new(),
            build,
        }
    }
    pub fn len(&self) -> usize {
        layout_k::la_map_len(&self.meta).unwrap() as usize
    }
    pub fn is_empty(&self) -> bool {
        layout_k::la_map_empty(&self.meta).unwrap() != 0
    }
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        let mut cursor = 0;
        core::iter::from_fn(move || {
            let next = layout_k::la_map_next(&self.meta, cursor).unwrap();
            if next == 0 {
                return None;
            }
            cursor = next;
            let (k, v) = self.entries[cursor as usize].as_ref().unwrap();
            Some((k, v))
        })
    }
    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.iter().map(|(k, _)| k)
    }
    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.iter().map(|(_, v)| v)
    }

    pub fn reserve(&mut self, additional: usize) {
        let reply = layout_k::la_map_reserve(&self.meta, additional as u64).unwrap();
        if reply != 0 {
            assert_eq!(reply >> 32, 3, "K map storage limit");
            self.grow(reply as u32 as usize);
        }
    }

    fn grow(&mut self, n: usize) {
        let mut fresh = alloc::vec![0;4*n];
        self.meta.resize(3 * (n + 1), 0);
        self.entries.resize_with(n + 1, || None);
        assert_eq!(layout_k::la_map_rebuild(&mut fresh, &self.meta).unwrap(), 0);
        *self.buckets.get_mut() = fresh;
    }

    fn publish(&mut self, hash: u64) -> usize {
        loop {
            let code =
                layout_k::la_map_publish(self.buckets.get_mut(), &mut self.meta, hash).unwrap();
            let n = code as u32 as usize;
            match code >> 32 {
                1 => return n,
                3 => self.grow(n),
                _ => panic!("K map storage limit"),
            }
        }
    }
}
impl<K, V, S: BuildHasher> HashMap<K, V, S> {
    fn locate<Q: Hash + Eq + ?Sized>(&self, query: &Q) -> (u64, Option<usize>)
    where
        K: Borrow<Q>,
    {
        let hash = self.build.hash_one(query);
        let mut id = 0;
        let mut equal = 0;
        loop {
            let code =
                layout_k::la_map_probe(&mut self.buckets.borrow_mut(), &self.meta, hash, id, equal)
                    .unwrap();
            id = code as u32;
            match code >> 32 {
                0 => return (hash, None),
                1 => return (hash, Some(id as usize)),
                2 => {
                    equal = (query == self.entries[id as usize].as_ref().unwrap().0.borrow()) as u32
                }
                _ => panic!("invalid K map cursor"),
            }
        }
    }
    pub fn get_key_value<Q: Hash + Eq + ?Sized>(&self, key: &Q) -> Option<(&K, &V)>
    where
        K: Borrow<Q>,
    {
        let (k, v) = self.entries[self.locate(key).1?].as_ref().unwrap();
        Some((k, v))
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
        self.locate(key).1.is_some()
    }
    pub fn get_mut<Q: Hash + Eq + ?Sized>(&mut self, key: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
    {
        let id = self.locate(key).1?;
        Some(&mut self.entries[id].as_mut().unwrap().1)
    }
    pub fn remove<Q: Hash + Eq + ?Sized>(&mut self, key: &Q) -> Option<V>
    where
        K: Borrow<Q>,
    {
        let id = self.locate(key).1?;
        assert_eq!(
            layout_k::la_map_remove(self.buckets.get_mut(), &mut self.meta, id as u32).unwrap(),
            1
        );
        Some(self.entries[id].take().unwrap().1)
    }
    pub fn insert(&mut self, key: K, value: V) -> Option<V>
    where
        K: Hash + Eq,
    {
        let (hash, token) = self.locate(&key);
        if let Some(id) = token {
            return Some(core::mem::replace(
                &mut self.entries[id].as_mut().unwrap().1,
                value,
            ));
        }
        let id = self.publish(hash);
        self.entries[id] = Some((key, value));
        None
    }
    pub fn entry(&mut self, key: K) -> Entry<'_, K, V, S>
    where
        K: Hash + Eq,
    {
        let (hash, token) = self.locate(&key);
        Entry(self, key, hash, token)
    }
}

pub struct Entry<'a, K, V, S>(&'a mut HashMap<K, V, S>, K, u64, Option<usize>);
impl<'a, K, V, S> Entry<'a, K, V, S> {
    pub fn or_insert_with(self, make: impl FnOnce() -> V) -> &'a mut V {
        let Entry(table, key, hash, token) = self;
        let id = match token {
            Some(id) => id,
            None => {
                let value = make();
                let id = table.publish(hash);
                table.entries[id] = Some((key, value));
                id
            }
        };
        &mut table.entries[id].as_mut().unwrap().1
    }
    pub fn or_insert(self, value: V) -> &'a mut V {
        self.or_insert_with(|| value)
    }

    pub fn or_default(self) -> &'a mut V
    where
        V: Default,
    {
        self.or_insert_with(V::default)
    }
}

impl<K: Borrow<Q>, Q: Hash + Eq + ?Sized, V, S: BuildHasher> Index<&Q> for HashMap<K, V, S> {
    type Output = V;
    fn index(&self, key: &Q) -> &V {
        self.get(key).unwrap()
    }
}

impl<K: Hash + Eq, V: PartialEq, S: BuildHasher> PartialEq for HashMap<K, V, S> {
    fn eq(&self, other: &Self) -> bool {
        let n = other.len() as u32;
        let (mut after, mut matched) = (0, 0);
        loop {
            let code = layout_k::la_map_equal(&self.meta, n, after, matched).unwrap();
            if code <= 1 {
                return code == 1;
            }
            assert_eq!(code >> 32, 2);
            after = code as u32;
            let (k, v) = self.entries[after as usize].as_ref().unwrap();
            matched = (other.get(k) == Some(v)) as u32;
        }
    }
}
impl<K: Eq + Hash, V: Eq, S: BuildHasher> Eq for HashMap<K, V, S> {}

pub struct Pairs<K, V, S> {
    table: HashMap<K, V, S>,
    cursor: u64,
}
impl<K, V, S> Iterator for Pairs<K, V, S> {
    type Item = (K, V);
    fn next(&mut self) -> Option<Self::Item> {
        self.cursor = layout_k::la_map_pairs_next(&self.table.meta, self.cursor).unwrap();
        let id = self.cursor as u32;
        (id != 0).then(|| self.table.entries[id as usize].take().unwrap())
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = (self.cursor >> 32) as usize;
        (left, Some(left))
    }
}
impl<K, V, S> IntoIterator for HashMap<K, V, S> {
    type Item = (K, V);
    type IntoIter = Pairs<K, V, S>;
    fn into_iter(self) -> Self::IntoIter {
        Pairs {
            cursor: layout_k::la_map_pairs_start(&self.meta).unwrap(),
            table: self,
        }
    }
}

pub struct HashSet<K>(HashMap<K, ()>);
impl<K: Hash + Eq> HashSet<K> {
    pub fn new() -> Self {
        Self(HashMap::new())
    }
    pub fn insert(&mut self, key: K) -> bool {
        self.0.insert(key, ()).is_none()
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
}

impl<K: Hash + Eq, V, S: BuildHasher> Extend<(K, V)> for HashMap<K, V, S> {
    fn extend<T: IntoIterator<Item = (K, V)>>(&mut self, values: T) {
        for (key, value) in values {
            self.insert(key, value);
        }
    }
}
