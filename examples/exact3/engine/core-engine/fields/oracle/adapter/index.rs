// The surrounding publication code borrows references into these views.
// Only K searches, inserts and erases keys. Rows and buckets follow the
// positions returned by K. No host map is built or consulted.
mod fields_index {
    use core::fmt;
    use fields_bindings::{ce_fields_index_edit, ce_fields_index_get, ce_fields_keyed_find, ce_keyed_put};

    #[derive(Clone, Default, PartialEq)]
    pub(crate) struct Ids(Vec<u32>);
    impl Ids {
        pub(crate) fn contains(&self, id: &u32) -> bool {
            ce_fields_index_get(&self.0, &[], u64::from(*id)).unwrap() != 0
        }
        pub(crate) fn insert(&mut self, id: u32) -> bool {
            self.0.push(0);
            let at = ce_fields_index_edit(&mut self.0, &mut [], true, id.into()).unwrap();
            assert!(at >= 0);
            if at == 0 { self.0.pop(); }
            at != 0
        }
        pub(crate) fn remove(&mut self, id: &u32) -> bool {
            let at = ce_fields_index_edit(&mut self.0, &mut [], false, (*id).into()).unwrap();
            assert!(at >= 0);
            if at != 0 { self.0.pop(); }
            at != 0
        }
        pub(crate) fn len(&self) -> usize { self.0.len() }
    }
    impl<'a> IntoIterator for &'a Ids {
        type Item = &'a u32;
        type IntoIter = core::slice::Iter<'a, u32>;
        fn into_iter(self) -> Self::IntoIter { self.0.iter() }
    }
    impl fmt::Debug for Ids {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_set().entries(self).finish()
        }
    }

    #[derive(Clone, PartialEq)]
    pub(crate) struct Nodes {
        pub(super) words: Vec<u64>,
        payload: Vec<(u64, u32)>,
    }
    impl Default for Nodes {
        fn default() -> Self { Self { words: vec![0], payload: Vec::new() } }
    }
    impl Nodes {
        fn slot(&self, id: &u32) -> Option<usize> {
            let pos = ce_fields_keyed_find(&self.words, false, (*id).into(), 0).unwrap();
            pos.checked_sub(1).map(|p| (p / 3) as usize)
        }
        pub(crate) fn get(&self, id: &u32) -> Option<&(u64, u32)> {
            self.slot(id).map(|i| &self.payload[i])
        }
        pub(crate) fn contains_key(&self, id: &u32) -> bool {
            fields_bindings::ce_keyed_holds(&self.words, *id).unwrap()
        }
        pub(super) fn remove(&mut self, id: &u32) {
            let i = self.slot(id).unwrap();
            assert_eq!(ce_keyed_put(&mut self.words, *id, false, 0, 0).unwrap(), 0);
            self.words.truncate(1 + self.words[0] as usize * 3);
            self.payload.remove(i);
        }
        pub(super) fn insert(&mut self, id: u32, pair: (u64, u32)) {
            self.words.extend_from_slice(&[0; 3]);
            assert_eq!(ce_keyed_put(&mut self.words, id, true, pair.0, pair.1).unwrap(), 0);
            let i = self.slot(&id).unwrap();
            let row = &self.words[1 + i*3..];
            self.payload.insert(i, (row[1], row[2] as u32));
        }
    }
    impl core::ops::Index<&u32> for Nodes {
        type Output = (u64, u32);
        fn index(&self, id: &u32) -> &Self::Output { self.get(id).unwrap() }
    }
    impl fmt::Debug for Nodes {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            let ids = self.words[1..].chunks_exact(3).map(|r| (r[0] >> 32) as u32);
            f.debug_map().entries(ids.zip(&self.payload)).finish()
        }
    }

    #[derive(Clone, Default, PartialEq)]
    pub(crate) struct Buckets {
        keys: Vec<u64>,
        rows: Vec<Ids>,
    }
    impl Buckets {
        fn slot(&self, key: &u64) -> Option<usize> {
            ce_fields_index_get(&[], &self.keys, *key).unwrap().checked_sub(1).map(|i| i as usize)
        }
        pub(crate) fn keys(&self) -> core::slice::Iter<'_, u64> { self.keys.iter() }
        pub(crate) fn values(&self) -> core::slice::Iter<'_, Ids> { self.rows.iter() }
        pub(crate) fn get(&self, key: &u64) -> Option<&Ids> {
            self.slot(key).map(|i| &self.rows[i])
        }
        pub(super) fn bucket(&mut self, key: u64) -> &mut Ids {
            self.keys.push(0);
            let p = ce_fields_index_edit(&mut [], &mut self.keys, true, key).unwrap();
            assert!(p >= 0);
            let i = if p == 0 {
                self.keys.pop();
                self.slot(&key).unwrap()
            } else {
                self.rows.insert(p as usize - 1, Ids::default());
                p as usize - 1
            };
            &mut self.rows[i]
        }
        pub(super) fn remove(&mut self, key: &u64) {
            let p = ce_fields_index_edit(&mut [], &mut self.keys, false, *key).unwrap();
            assert!(p > 0);
            self.keys.pop();
            self.rows.remove(p as usize - 1);
        }
    }
    impl fmt::Debug for Buckets {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_map().entries(self.keys().zip(self.values())).finish()
        }
    }
}
