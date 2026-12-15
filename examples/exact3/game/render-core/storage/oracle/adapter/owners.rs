type ScopedOwner = (Scope, Owner);
type Bucket = Vec<(ScopedOwner, (u32, u32))>;

#[derive(Default)]
struct Owners(Index<Bucket>);

// A private probe result is consumed by one get, acquire or release.
// No directory edit or callback may intervene before it is consumed.
struct Location {
    payload: Option<usize>,
    bucket: u32,
    row: usize,
    found: bool,
}

fn owner_columns(key: &ScopedOwner) -> (u64, u32, u32, u32, &[u8]) {
    let view = key.0.map_or(0, |id| u64::from(id.0) + 1);
    match &key.1 {
        Owner::Entity(e) => (view, 0, e.index, e.generation, &[]),
        Owner::Instance { scope: (a, b), key } => (view, 1, *a, *b, key.as_ref()),
    }
}
impl Owners {
    fn locate(&self, key: &ScopedOwner) -> Location {
        let (v, t, a, b, s) = owner_columns(key);
        let bucket = k::rc_owner_bucket(v, t, a, b, s).unwrap();
        let payload = self.0.locate(bucket);
        let rows = payload.map_or(&[][..], |at| self.0.values[at].as_ref().unwrap().as_slice());
        let n = u32::try_from(rows.len()).unwrap();
        let mut step = k::rc_owner_probe(n, 0, 2).unwrap();
        while step >> 32 == 0 {
            let (vv, tt, aa, bb, ss) = owner_columns(&rows[step as usize].0);
            let cmp = k::rc_order_cmp(v, t, a, b, s, 0, vv, tt, aa, bb, ss, 0).unwrap();
            step = k::rc_owner_probe(n, step as u32, cmp).unwrap();
        }
        assert_ne!(step, u64::MAX);
        Location {
            payload,
            bucket,
            row: step as u32 as usize,
            found: step >> 32 == 1,
        }
    }
    fn row_mut(&mut self, pos: &Location) -> &mut (u32, u32) {
        &mut self.0.values[pos.payload.unwrap()].as_mut().unwrap()[pos.row].1
    }
    fn get(&self, key: &ScopedOwner) -> Option<&(u32, u32)> {
        let pos = self.locate(key);
        pos.found
            .then(|| &self.0.values[pos.payload.unwrap()].as_ref().unwrap()[pos.row].1)
    }
    fn insert(&mut self, pos: Location, key: ScopedOwner, payload: (u32, u32)) {
        if pos.row == 0 {
            self.0.set(pos.bucket, vec![(key, payload)]);
        } else {
            let rows = self.0.values[pos.payload.unwrap()].as_mut().unwrap();
            assert_eq!(pos.row, rows.len());
            rows.push((key, payload));
        }
    }
    fn remove(&mut self, pos: Location) {
        let rows = self.0.values[pos.payload.unwrap()].as_mut().unwrap();
        let action = k::rc_owner_forget(rows.len() as u32, pos.row as u32).unwrap();
        assert_ne!(action, u64::MAX);
        if action >> 32 == 1 {
            self.0.erase(pos.bucket);
        } else {
            rows.swap(pos.row, action as usize);
            rows.pop();
        }
    }
}
