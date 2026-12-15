// Stable host slots. Search, reservation and pressure policy live in K.
use exact_layout::{BidiLevel, FeatureSetId, FontId, Lang};
pub(crate) trait Key {
    fn raw_key(&self) -> [u64; 3];
    const SCALAR: bool = false;
}
fn identity(font: FontId) -> u64 {
    (u64::from(font.0) << 32) | u64::from(font.size().to_bits())
}
impl Key for FontId {
    fn raw_key(&self) -> [u64; 3] {
        [identity(*self), 0, 0]
    }
}
impl Key for (FontId, Lang) {
    fn raw_key(&self) -> [u64; 3] {
        [identity(self.0), self.1 .0.into(), 0]
    }
}
impl Key for usize {
    fn raw_key(&self) -> [u64; 3] {
        [*self as u64, 0, 0]
    }
}
impl Key for u16 {
    fn raw_key(&self) -> [u64; 3] {
        [u64::from(*self), 0, 0]
    }
}
impl Key for (FontId, Lang, BidiLevel, FeatureSetId, char) {
    const SCALAR: bool = true;
    fn raw_key(&self) -> [u64; 3] {
        [
            identity(self.0),
            (u64::from(self.1 .0) << 32) | u64::from(self.3 .0),
            (u64::from(self.2 .0) << 32) | self.4 as u64,
        ]
    }
}
impl Key for (FontId, Lang, u32) {
    fn raw_key(&self) -> [u64; 3] {
        [identity(self.0), u64::from(self.1 .0), u64::from(self.2)]
    }
}
pub(crate) struct Slots<K, T> {
    index: Vec<u64>,
    values: Vec<T>,
    key: std::marker::PhantomData<K>,
}
impl<K, T> Default for Slots<K, T> {
    fn default() -> Self {
        Self {
            index: vec![],
            values: vec![],
            key: std::marker::PhantomData,
        }
    }
}
impl<K: Key, T> Slots<K, T> {
    pub(crate) fn clear(&mut self) {
        self.index.clear();
        self.values.clear();
    }
    pub(crate) fn get(&self, key: &K) -> Option<&T> {
        let [a, b, c] = key.raw_key();
        self.values.get(
            k::ct_find_slot(&self.index, a, b, c)
                .unwrap()
                .checked_sub(1)? as usize,
        )
    }
    pub(crate) fn contains_key(&self, key: &K) -> bool {
        self.get(key).is_some()
    }
    pub(crate) fn insert(&mut self, key: K, value: T) {
        let [a, b, c] = key.raw_key();
        let n = self.index.len();
        self.index.resize(n + 4, 0);
        let op = k::ct_reserve(&mut self.index, a, b, c, K::SCALAR).unwrap();
        let slot = (op as u32).checked_sub(1).unwrap() as usize;
        match op >> 32 {
            0 => {
                self.index.truncate(n);
                self.values[slot] = value;
            }
            1 => {
                assert_eq!(slot, self.values.len());
                self.values.push(value);
            }
            2 => {
                self.index.truncate(4);
                self.values.clear();
                self.values.push(value);
            }
            _ => unreachable!(),
        }
    }
}
impl<K: Key, T> std::ops::Index<&K> for Slots<K, T> {
    type Output = T;
    fn index(&self, key: &K) -> &T {
        self.get(key).unwrap()
    }
}
pub(crate) fn find_name<'a>(name: &str, names: impl Iterator<Item = &'a str>) -> usize {
    let mut bytes = Vec::new();
    let ends: Vec<_> = names
        .map(|n| {
            bytes.extend_from_slice(n.as_bytes());
            bytes.len() as u32
        })
        .collect();
    k::ct_register(name.as_bytes(), &bytes, &ends).unwrap() as usize
}

pub(crate) struct Named<T>(Vec<(String, T)>);
impl<T> Default for Named<T> {
    fn default() -> Self { Self(Vec::new()) }
}
impl<T> Named<T> {
    fn position(&self, key: &str) -> usize {
        find_name(key, self.0.iter().map(|row| row.0.as_str()))
    }
    pub(crate) fn get(&self, key: &str) -> Option<&T> {
        self.0.get(self.position(key)).map(|row| &row.1)
    }
    pub(crate) fn insert(&mut self, key: String, value: T) {
        let pos = self.position(&key);
        if pos == self.0.len() {
            self.0.push((key, value));
        } else {
            self.0[pos].1 = value;
        }
    }
}
impl Key for Lang {
    fn raw_key(&self) -> [u64; 3] {
        [self.0.into(), 0, 0]
    }
}
impl<K: Key, T> Slots<K, T> {
    pub(crate) fn get_mut(&mut self, key: &K) -> Option<&mut T> {
        let [a,b,c]=key.raw_key();
        let slot=k::ct_find_slot(&self.index,a,b,c).unwrap().checked_sub(1)?;
        self.values.get_mut(slot as usize)
    }
}
