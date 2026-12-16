use laser_style as k;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex, Weak};

type Slot<K, V> = Option<(K, Weak<Value<K, V>>)>;
#[doc(hidden)]
pub struct Table<K: Clone + Eq + Hash + 'static, V: 'static> {
    keys: Vec<Slot<K, V>>,
    ids: Vec<u64>,
    owners: Mutex<Vec<k::KsByteOwner>>,
    next: usize,
}

impl<K: Clone + Eq + Hash, V> Table<K, V> {
    pub fn new() -> Self {
        Self {
            keys: Vec::new(),
            ids: Vec::new(),
            owners: Mutex::new(Vec::new()),
            next: 0,
        }
    }

    fn bytes(key: &K) -> Option<&[u8]> {
        (key as &dyn std::any::Any)
            .downcast_ref::<Arc<[u8]>>()
            .map(AsRef::as_ref)
            .filter(|s: &&[u8]| s.len() <= u32::MAX as usize)
    }

    fn locate(&self, key: &K) -> (u64, Option<u32>) {
        let bytes = Self::bytes(key);
        let mut hash = [0];
        if bytes.is_none() {
            let mut h = std::collections::hash_map::DefaultHasher::new();
            key.hash(&mut h);
            hash[0] = h.finish();
        }
        let mut cursor = 0;
        loop {
            let prior = (cursor != 0).then(|| &self.keys[cursor as usize].as_ref().unwrap().0);
            let next = k::ks_calc_find_key(
                &self.ids,
                cursor,
                bytes.is_some(),
                bytes.is_none() && prior == Some(key),
                bytes.unwrap_or_default(),
                prior.and_then(Self::bytes).unwrap_or_default(),
                &mut hash,
            )
            .unwrap();
            match next {
                0 => return (hash[0], None),
                u32::MAX => return (hash[0], Some(cursor)),
                _ => cursor = next,
            }
        }
    }

    pub fn intern(table: &'static Mutex<Self>, key: K, value: V) -> Arc<Value<K, V>> {
        let mut t = table.lock().unwrap_or_else(|e| e.into_inner());
        let (hash, found) = t.locate(&key);
        if let Some(slot) = found {
            let id = t.owners.get_mut().unwrap()[slot as usize].entry.id;
            if let Some(v) = t.get(id as usize) {
                return v;
            }
        }
        let last = t.next as u64;
        let size = Self::bytes(&key).map_or(0, |s| s.len() as u32);
        let slot = loop {
            let t = &mut *t;
            let result = k::ks_calc_register(
                hash,
                last,
                usize::BITS == 64,
                size,
                &mut t.ids,
                t.owners.get_mut().unwrap(),
            )
            .unwrap();
            if result == 0 {
                // A failed checked_add leaves the old counter. An ID that
                // exceeds the handle range is assigned before Rust panics.
                t.next = t.next.saturating_add(1);
                panic!("calculation handle space");
            }
            let count = (result >> 32) as usize;
            if count == 0 {
                break result as u32;
            }
            t.ids.resize(count * 6, 0);
            t.keys.resize_with(count, || None);
            t.owners
                .get_mut()
                .unwrap()
                .resize(count, Default::default());
        };
        t.next = t.ids[3] as usize;
        let item = Arc::new(Value {
            id: t.next,
            key: key.clone(),
            value,
            table,
            slot,
        });
        t.keys[slot as usize] = Some((key, Arc::downgrade(&item)));
        item
    }

    pub fn get(&self, id: usize) -> Option<Arc<Value<K, V>>> {
        let mut owners = self.owners.lock().unwrap();
        let slot = k::ks_calc_upgrade(&self.ids, id as u64, &mut owners).unwrap();
        if slot == 0 {
            return None;
        }
        let result = self.keys[slot as usize].as_ref().unwrap().1.upgrade();
        assert_eq!(
            k::ks_calc_release(&self.ids, id as u64, &mut owners).unwrap(),
            1
        );
        result
    }

    #[cfg(test)]
    pub(super) fn contains(&self, key: &K) -> bool {
        self.locate(key).1.is_some()
    }
}

#[doc(hidden)]
pub struct Value<K: Clone + Eq + Hash + 'static, V: 'static> {
    pub id: usize,
    pub key: K,
    pub value: V,
    table: &'static Mutex<Table<K, V>>,
    slot: u32,
}

impl<K: Clone + Eq + Hash, V> Drop for Value<K, V> {
    fn drop(&mut self) {
        let mut t = self.table.lock().unwrap_or_else(|e| e.into_inner());
        let t = &mut *t;
        let status = k::ks_calc_drop(
            self.id as u64,
            self.slot,
            &mut t.ids,
            t.owners.get_mut().unwrap(),
        )
        .unwrap();
        assert_ne!(status, 0);
        t.keys[self.slot as usize] = None;
        if status == 2 {
            t.keys = Vec::new();
            t.ids = Vec::new();
            *t.owners.get_mut().unwrap() = Vec::new();
        }
    }
}
