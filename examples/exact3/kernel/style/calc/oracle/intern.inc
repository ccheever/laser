use laser_style as k;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex, Weak};

type Slot<K, V> = Option<(K, Weak<Value<K, V>>)>;
#[doc(hidden)]
pub struct Table<K: Clone + Eq + Hash + 'static, V: 'static> {
    keys: Vec<Slot<K, V>>,
    ids: Vec<u64>,
    next: usize,
}

impl<K: Clone + Eq + Hash, V> Table<K, V> {
    pub fn new() -> Self {
        Self {
            keys: Vec::new(),
            ids: Vec::new(),
            next: 0,
        }
    }

    fn digest(key: &K) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        key.hash(&mut h);
        h.finish()
    }

    fn locate(&mut self, hash: u64, key: &K) -> Option<u32> {
        let mut cursor = 0;
        loop {
            cursor = k::ks_calc_lookup(&self.ids, hash, 0, cursor).unwrap();
            if cursor == 0 {
                return None;
            }
            if &self.keys[cursor as usize].as_ref().unwrap().0 == key {
                return Some(cursor);
            }
        }
    }

    pub fn intern(table: &'static Mutex<Self>, key: K, value: V) -> Arc<Value<K, V>> {
        let mut t = table.lock().unwrap_or_else(|e| e.into_inner());
        let hash = Self::digest(&key);
        if let Some(slot) = t.locate(hash, &key) {
            if let Some(v) = t.keys[slot as usize].as_ref().unwrap().1.upgrade() {
                return v;
            }
        }
        let id = k::ks_calc_next(t.next as u64, usize::BITS == 64).unwrap();
        assert_ne!(id, 0, "calculation handle space");
        let mut slot = k::ks_calc_index(&mut t.ids, 3, hash, id, 0).unwrap();
        if slot == 0 {
            let count = t.keys.len().max(4) * 2;
            t.ids.resize(count * 6, 0);
            t.keys.resize_with(count, || None);
            assert_eq!(
                k::ks_calc_index(&mut t.ids, 0, 0, 0, 0).unwrap(),
                count as u32 - 1
            );
            slot = k::ks_calc_index(&mut t.ids, 3, hash, id, 0).unwrap();
            assert_ne!(slot, 0);
        }
        t.next = id as usize;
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
        if id == 0 {
            return None;
        }
        let slot = k::ks_calc_lookup(&self.ids, 0, id as u64, 0).unwrap() as usize;
        self.keys.get(slot)?.as_ref()?.1.upgrade()
    }

    #[cfg(test)]
    pub(super) fn contains(&self, key: &K) -> bool {
        let hash = Self::digest(key);
        let mut cursor = 0;
        loop {
            cursor = k::ks_calc_lookup(&self.ids, hash, 0, cursor).unwrap();
            if cursor == 0 {
                return false;
            }
            if &self.keys[cursor as usize].as_ref().unwrap().0 == key {
                return true;
            }
        }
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
        let current = t
            .locate(Table::<K, V>::digest(&self.key), &self.key)
            .unwrap();
        let flags = k::ks_calc_unlink(current.into(), self.slot.into()).unwrap();
        if flags & 1 != 0 {
            assert_eq!(
                k::ks_calc_index(&mut t.ids, 4, 0, self.id as u64, self.slot).unwrap(),
                self.slot
            );
            t.keys[self.slot as usize] = None;
        }
        if k::ks_calc_index(&mut t.ids, 5, 0, 0, 0).unwrap()==1 {
            t.keys.clear();
            t.ids.clear();
        }
    }
}
