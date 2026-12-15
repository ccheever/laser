// Comparison arm with the same bucket digest, full-key equality,
// collision vectors and swap removal. The directory is Rust KeyMap.
type OwnerKey = (Scope, Owner);
type OwnerRow = (u32, u32);
#[derive(Default)]
struct Buckets(KeyMap<u32, Vec<(OwnerKey, OwnerRow)>>);
impl Buckets {
    fn hash((view, key): &OwnerKey) -> u32 {
        let view = view.map_or(0, |id| u64::from(id.0) + 1);
        let (tag, a, b, s): (u32, u32, u32, &[u8]) = match key {
            Owner::Entity(e) => (0, e.index, e.generation, &[]),
            Owner::Instance { scope: (a, b), key } => (1, *a, *b, key.as_ref()),
        };
        let mut h = 2166136261u32;
        for word in [view as u32, (view >> 32) as u32, tag, a, b]
            .into_iter()
            .chain(s.iter().copied().map(u32::from))
        {
            h = (h ^ word).wrapping_mul(16777619);
        }
        h
    }
    fn get(&self, key: &OwnerKey) -> Option<&OwnerRow> {
        self.0
            .get(Self::hash(key))?
            .iter()
            .find(|r| &r.0 == key)
            .map(|r| &r.1)
    }
    fn get_mut(&mut self, key: &OwnerKey) -> Option<&mut OwnerRow> {
        self.0
            .get_mut(Self::hash(key))?
            .iter_mut()
            .find(|r| &r.0 == key)
            .map(|r| &mut r.1)
    }
    fn insert(&mut self, key: OwnerKey, row: OwnerRow) {
        let h = Self::hash(&key);
        if let Some(bucket) = self.0.get_mut(h) {
            bucket.push((key, row));
        } else {
            self.0.set(h, vec![(key, row)]);
        }
    }
    fn remove(&mut self, key: &OwnerKey) {
        let h = Self::hash(key);
        let bucket = self.0.get_mut(h).unwrap();
        let at = bucket.iter().position(|r| &r.0 == key).unwrap();
        if bucket.len() == 1 {
            self.0.erase(h);
        } else {
            bucket.swap_remove(at);
        }
    }
}
