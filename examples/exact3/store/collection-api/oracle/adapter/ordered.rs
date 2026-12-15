impl<K, V> Map<K, V> {
    fn search<Q: Ord + ?Sized>(&self, key: &Q) -> (usize, Result<usize, usize>)
    where
        K: Borrow<Q>,
    {
        let mut a = [0; 8];
        a[0] = self.rest.len() as u64;
        let mut phase = 0;
        loop {
            phase = ca_boundary::ffi::ca_seek(phase, &mut a).unwrap();
            let leaf = a[4] as usize;
            let index = a[5] as usize;
            let items = self.leaf(leaf);
            match phase {
                1 => a[6] = (items.last().unwrap().0.borrow().cmp(key) as i32 + 1) as u64,
                2 => a[7] = items.len() as u64,
                3 => a[6] = (items[index].0.borrow().cmp(key) as i32 + 1) as u64,
                4 => return (leaf, Ok(index)),
                5 => return (leaf, Err(index)),
                _ => unreachable!(),
            }
        }
    }
    fn action(&mut self, op: u32, leaf: usize, index: usize) -> (u32, [u64; 10]) {
        let mut a = [
            leaf as u64,
            index as u64,
            0,
            0,
            self.rest.len() as u64,
            self.rest.capacity() as u64,
            self.len as u64,
            0,
            0,
            0,
        ];
        if leaf <= self.rest.len() {
            let entries = self.leaf(leaf);
            a[2] = entries.len() as u64;
            a[3] = entries.capacity() as u64;
        }
        let action = ca_boundary::ffi::ca_leaf_action(op, &mut a).unwrap();
        self.len = a[6] as usize;
        #[cfg(test)]
        {
            self.moved += a[8] as usize;
            self.leaf_moves += a[9] as usize;
        }
        (action, a)
    }
    fn insert_at(&mut self, leaf: usize, index: usize, entry: (K, V)) -> &mut V {
        let (op, a) = self.action(1, leaf, index);
        if op == 2 {
            let right = self.leaf_mut(leaf).split_off(a[7] as usize);
            self.rest.insert(leaf, right);
        }
        let entries = self.leaf_mut(a[0] as usize);
        entries.insert(a[1] as usize, entry);
        &mut entries[a[1] as usize].1
    }
    fn remove_at(&mut self, leaf: usize, index: usize) -> (K, V) {
        let (op, _) = self.action(2, leaf, index);
        let entry = self.leaf_mut(leaf).remove(index);
        match op {
            3 => {}
            4 => self.first = self.rest.pop_front().unwrap(),
            5 => {
                self.rest.remove(leaf - 1);
            }
            _ => unreachable!(),
        }
        entry
    }
    pub fn retain(&mut self, mut keep: impl FnMut(&K, &mut V) -> bool) {
        let (mut leaf, mut slot) = (0, 0);
        loop {
            let (op, a) = self.action(3, leaf, slot);
            if op == 0 {
                return;
            }
            leaf = a[0] as usize;
            slot = a[1] as usize;
            let (key, value) = &mut self.leaf_mut(leaf)[slot];
            if keep(key, value) {
                slot = self.action(4, leaf, slot).1[1] as usize;
            } else {
                self.remove_at(leaf, slot);
            }
        }
    }
    fn bound<Q: Ord + ?Sized>(&self, bound: Bound<&Q>, upper: bool) -> (u64, u64)
    where
        K: Borrow<Q>,
    {
        let (leaf, found, mode) = match bound {
            Bound::Included(key) => {
                let (l, p) = self.search(key);
                (l, p, 1)
            }
            Bound::Excluded(key) => {
                let (l, p) = self.search(key);
                (l, p, 2)
            }
            Bound::Unbounded => (if upper { self.rest.len() } else { 0 }, Err(0), 0),
        };
        let slot = ca_boundary::ffi::ca_endpoint(
            mode,
            upper,
            found.is_ok(),
            found.unwrap_or_else(|i| i) as u64,
            self.leaf(leaf).len() as u64,
        )
        .unwrap();
        (leaf as u64, slot)
    }
    pub fn range<Q: Ord + ?Sized>(
        &self,
        (lo, hi): (Bound<&Q>, Bound<&Q>),
    ) -> impl DoubleEndedIterator<Item = (&K, &V)>
    where
        K: Borrow<Q>,
    {
        let (a, b) = self.bound(lo, false);
        let (c, d) = self.bound(hi, true);
        Walk {
            map: self,
            cursor: [a, b, c, d, 0, 0],
        }
    }
    pub fn first_key_value(&self) -> Option<(&K, &V)> {
        self.iter().next()
    }
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = (&K, &V)> {
        let end = self.rest.len();
        Walk {
            map: self,
            cursor: [0, 0, end as u64, self.leaf(end).len() as u64, 0, 0],
        }
    }
    pub fn keys(&self) -> impl DoubleEndedIterator<Item = &K> {
        self.iter().map(|(k, _)| k)
    }
    pub fn values(&self) -> impl DoubleEndedIterator<Item = &V> + ExactSizeIterator {
        Exact {
            items: self.iter().map(|(_, v)| v),
            len: self.len,
        }
    }
}
struct Walk<'a, K, V> {
    map: &'a Map<K, V>,
    cursor: [u64; 6],
}
impl<'a, K, V> Walk<'a, K, V> {
    fn take_one(&mut self, reverse: bool) -> Option<(&'a K, &'a V)> {
        let i = if reverse {
            self.cursor[2].saturating_sub(1)
        } else {
            self.cursor[0]
        };
        let width = self.map.leaf(i as usize).len() as u64;
        if ca_boundary::ffi::ca_cursor(reverse, width, &mut self.cursor).unwrap() == 0 {
            return None;
        }
        let (k, v) = &self.map.leaf(self.cursor[4] as usize)[self.cursor[5] as usize];
        Some((k, v))
    }
}
impl<'a, K, V> Iterator for Walk<'a, K, V> {
    type Item = (&'a K, &'a V);
    fn next(&mut self) -> Option<Self::Item> {
        self.take_one(false)
    }
}
impl<K, V> DoubleEndedIterator for Walk<'_, K, V> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.take_one(true)
    }
}

// Consuming iteration moves each payload out of the selected leaf. The
// order and removal rules are the same as for borrowed iteration.
pub struct Drain<K, V>(Map<K, V>);
impl<K, V> Iterator for Drain<K, V> {
    type Item = (K, V);
    fn next(&mut self) -> Option<Self::Item> {
        if self.0.is_empty() {
            return None;
        }
        Some(self.0.remove_at(0, 0))
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.0.len(), Some(self.0.len()))
    }
}
impl<K, V> DoubleEndedIterator for Drain<K, V> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.0.is_empty() {
            return None;
        }
        let leaf = self.0.rest.len();
        let slot = self.0.leaf(leaf).len() - 1;
        Some(self.0.remove_at(leaf, slot))
    }
}
impl<K, V> IntoIterator for Map<K, V> {
    type Item = (K, V);
    type IntoIter = Drain<K, V>;
    fn into_iter(self) -> Self::IntoIter {
        Drain(self)
    }
}
impl<K, V> Map<K, V> {
    fn cardinality(&self) -> (usize, bool) {
        let mut a = [0; 10];
        a[2] = self.first.len() as u64;
        a[4] = self.rest.len() as u64;
        a[6] = self.len as u64;
        let present = ca_boundary::ffi::ca_leaf_action(5, &mut a).unwrap();
        (a[6] as usize, present == 0)
    }
    pub fn len(&self) -> usize {
        self.cardinality().0
    }
    pub fn is_empty(&self) -> bool {
        self.cardinality().1
    }
    pub fn clear(&mut self) {
        self.retain(|_, _| false);
    }
}
