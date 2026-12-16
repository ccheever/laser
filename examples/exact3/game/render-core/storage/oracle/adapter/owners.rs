type ScopedOwner = (Scope, Owner);
type Bucket = Vec<u32>;

#[derive(Default)]
struct Owners {
    buckets: Index<Bucket>,
    book: k::RcStorageBook,
    rows: Vec<k::RcStorageClaim>,
    // Opaque Rc payloads. K decides when both claims are gone.
    keys: Vec<Option<ScopedOwner>>,
}

// A private probe result is consumed by one get, acquire or release.
// No directory edit or callback may intervene before it is consumed.
struct Location {
    payload: Option<usize>,
    bucket: u32,
    row: usize,
    found: bool,
}

fn owner_columns(key: &ScopedOwner) -> (u64, u32, u32, u32, &[u8]) {
    let view = ScopeKey(key.0).pack();
    match &key.1 {
        Owner::Entity(e) => (view, 0, e.index, e.generation, &[]),
        Owner::Instance { scope: (a, b), key } => (view, 1, *a, *b, key.as_ref()),
    }
}
impl Owners {
    fn locate(&self, key: &ScopedOwner) -> Location {
        let (v, t, a, b, s) = owner_columns(key);
        let bucket = k::rc_owner_bucket(v, t, a, b, s).unwrap();
        let payload = self.buckets.locate(bucket);
        let rows = payload.map_or(&[][..], |at| {
            self.buckets.values[at].as_ref().unwrap().as_slice()
        });
        let n = u32::try_from(rows.len()).unwrap();
        let mut step = k::rc_owner_probe(n, 0, 2).unwrap();
        while step >> 32 == 0 {
            let (vv, tt, aa, bb, ss) = owner_columns(
                self.keys[rows[step as usize] as usize - 1]
                    .as_ref()
                    .unwrap(),
            );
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
    fn id(&self, pos: &Location) -> u32 {
        self.buckets.values[pos.payload.unwrap()].as_ref().unwrap()[pos.row]
    }

    fn bind(&mut self, pos: Location, key: &ScopedOwner, slot: u32) {
        if self.book.free == 0 {
            self.rows.push(Default::default());
            self.keys.push(None);
        }
        let id = k::rc_owner_bind(&mut self.book, &mut self.rows, slot).unwrap();
        assert_ne!(id, 0);
        self.keys[id as usize - 1] = Some(key.clone());
        let bucket = if let Some(at) = pos.payload {
            self.buckets.values[at].as_mut().unwrap()
        } else {
            self.buckets.set(pos.bucket, Vec::new());
            self.buckets.get_mut(pos.bucket).unwrap()
        };
        bucket.push(0);
        let n = k::rc_owner_links(bucket, pos.row as u32, id, true).unwrap();
        assert_eq!(n as usize, bucket.len());
    }

    fn release(&mut self, pos: Location) -> Option<u32> {
        let id = self.id(&pos);
        let r = self.rows[id as usize - 1];
        let result = k::rc_pose_use(r.slot, r.users, false).unwrap();
        let action = k::rc_owner_retire(&mut self.book, &mut self.rows, id, result).unwrap();
        assert_ne!(action, 0);
        if result >> 32 != 0 {
            return None;
        }
        let bucket = self.buckets.values[pos.payload.unwrap()].as_mut().unwrap();
        let step = k::rc_owner_forget(bucket.len() as u32, pos.row as u32).unwrap();
        let n = k::rc_owner_links(bucket, pos.row as u32, id, false).unwrap();
        assert_eq!(n, step as u32);
        bucket.truncate(n as usize);
        if step >> 32 == 1 {
            self.buckets.erase(pos.bucket);
        }
        if action >> 32 != 0 {
            self.keys[id as usize - 1] = None;
        }
        Some(r.slot)
    }

    fn taken(&mut self) -> Vec<ScopedOwner> {
        let mut output = Vec::with_capacity(self.book.pending as usize);
        while self.book.pending != 0 {
            let action = k::rc_owner_drain(&mut self.book, &mut self.rows).unwrap();
            assert_ne!(action, 0);
            let key = &mut self.keys[action as u32 as usize - 1];
            output.push(if action >> 32 != 0 {
                key.take().unwrap()
            } else {
                key.as_ref().unwrap().clone()
            });
        }
        output
    }
}
