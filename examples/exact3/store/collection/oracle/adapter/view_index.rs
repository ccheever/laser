use col_boundary as k;
use std::ops::Bound;
#[derive(Clone)]
pub(super) struct Index<T> {
    h: Vec<u64>,
    data: Vec<u8>,
    values: Vec<Option<(Vec<u8>, T)>>,
}
impl<T> Default for Index<T> {
    fn default() -> Self {
        Self::new()
    }
}
impl<T> Index<T> {
    pub(super) fn new() -> Self {
        Self {
            h: vec![],
            data: vec![],
            values: vec![],
        }
    }
    fn slot(&self, key: &[u8]) -> usize {
        k::col_view_slot(&self.h, &self.data, key).unwrap() as usize
    }
    pub(super) fn get(&self, key: &[u8]) -> Option<&T> {
        self.slot(key)
            .checked_sub(1)
            .map(|i| &self.values[i].as_ref().unwrap().1)
    }
    pub(super) fn contains(&self, key: &[u8]) -> bool {
        self.slot(key) > 0
    }
    fn edit(&mut self, key: &[u8], mode: u32) -> Option<usize> {
        loop {
            match k::col_view_edit(
                &mut self.h,
                &mut self.data,
                key,
                mode,
                u32::try_from(self.values.len()).expect("collection ABI range"),
            )
            .unwrap()
            {
                0 => self.data.resize((self.data.len() * 2).max(64), 0),
                1 => self.h.resize((self.h.len() * 2).max(18), 0),
                2 => return None,
                i => return Some(i as usize - 3),
            }
        }
    }
    pub(super) fn insert(&mut self, key: Vec<u8>, v: T) {
        let slot = self.edit(&key, 0).unwrap();
        if slot == self.values.len() {
            self.values.push(None)
        }
        self.values[slot] = Some((key, v))
    }
    pub(super) fn remove(&mut self, key: &[u8]) -> Option<T> {
        let slot = self.edit(key, 1)?;
        self.values[slot].take().map(|item| item.1)
    }
    pub(super) fn clear(&mut self) {
        self.edit(&[], 2);
        self.values.clear()
    }
    pub(super) fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub(super) fn len(&self) -> usize {
        self.h.first().copied().unwrap_or_default() as usize
    }
    pub(super) fn iter(
        &self,
    ) -> impl ExactSizeIterator<Item = (&Vec<u8>, &T)> + DoubleEndedIterator {
        self.range((Bound::Unbounded, Bound::Unbounded))
    }
    pub(super) fn values(&self) -> impl ExactSizeIterator<Item = &T> + DoubleEndedIterator {
        self.iter().map(|e| e.1)
    }
    pub(super) fn range(
        &self,
        bounds: (Bound<&[u8]>, Bound<&[u8]>),
    ) -> impl ExactSizeIterator<Item = (&Vec<u8>, &T)> + DoubleEndedIterator {
        let bound = |b: Bound<&[u8]>, upper| {
            let (mode, key) = match b {
                Bound::Unbounded => (0, &[][..]),
                Bound::Included(k) => (1, k),
                Bound::Excluded(k) => (2, k),
            };
            k::col_view_range(&self.h, &self.data, key, mode, upper).unwrap()
        };
        (bound(bounds.0, false)..bound(bounds.1, true)).map(move |i| {
            let slot = k::col_view_index(&self.h, i).unwrap() as usize;
            let pair = self.values[slot - 1].as_ref().unwrap();
            (&pair.0, &pair.1)
        })
    }
}
impl<T> std::ops::Index<&Vec<u8>> for Index<T> {
    type Output = T;
    fn index(&self, key: &Vec<u8>) -> &T {
        self.get(key).unwrap()
    }
}
impl<T> FromIterator<(Vec<u8>, T)> for Index<T> {
    fn from_iter<I: IntoIterator<Item = (Vec<u8>, T)>>(i: I) -> Self {
        let mut m = Self::new();
        for (k, v) in i {
            m.insert(k, v)
        }
        m
    }
}
