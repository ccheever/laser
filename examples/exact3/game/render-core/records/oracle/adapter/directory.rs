#[derive(Default)]
struct Directory {
    keys: Vec<k::RcRecordKey>,
    #[cfg(debug_assertions)]
    probes: std::cell::Cell<u64>,
}

fn record_key(key: &Key, slot: u32) -> k::RcRecordKey {
    let (kind, first, second) = match &key.1 {
        Owner::Entity(e) => (0, e.index, e.generation),
        Owner::Instance { scope, .. } => (1, scope.0, scope.1),
    };
    k::RcRecordKey {
        scope: Users::scope(ScopeKey(key.0)),
        kind,
        first,
        second,
        part: key.2,
        slot,
    }
}

fn instance_bytes(owner: &Owner) -> &[u8] {
    let Owner::Instance { key, .. } = owner else {
        unreachable!()
    };
    key
}

impl Directory {
    fn seek(&self, rows: &[Option<Row>], key: &Key) -> k::RcKeySearch {
        let query = record_key(key, 0);
        let mut cursor = k::rc_key_search(
            &self.keys,
            &query,
            &Default::default(),
            &[],
            &[],
            false,
            false,
        )
        .unwrap();
        while cursor.code == 1 {
            let row = rows[cursor.slot as usize].as_ref().expect("a live key");
            let mut left = instance_bytes(&row.owner);
            let mut right = instance_bytes(&key.1);
            loop {
                let (a, rest_a) = left.split_at(left.len().min(u32::MAX as usize));
                let (b, rest_b) = right.split_at(right.len().min(u32::MAX as usize));
                let slot = cursor.slot;
                cursor = k::rc_key_search(
                    &self.keys,
                    &query,
                    &cursor,
                    a,
                    b,
                    !rest_a.is_empty(),
                    !rest_b.is_empty(),
                )
                .unwrap();
                if cursor.code != 1 || cursor.slot != slot {
                    break;
                }
                left = rest_a;
                right = rest_b;
            }
        }
        assert!(matches!(cursor.code, 2 | 3));
        #[cfg(debug_assertions)]
        self.probes
            .set(self.probes.get() + u64::from(cursor.visits));
        cursor
    }

    fn insert(&mut self, rows: &[Option<Row>], key: &Key, slot: u32) {
        let pos = self.seek(rows, key);
        assert_eq!(pos.code, 3);
        self.keys.push(Default::default());
        assert!(k::rc_key_splice(&mut self.keys, &pos, &record_key(key, slot)).unwrap());
    }

    fn remove(&mut self, rows: &[Option<Row>], key: &Key) -> Option<u32> {
        let pos = self.seek(rows, key);
        if pos.code == 3 {
            return None;
        }
        assert!(k::rc_key_splice(&mut self.keys, &pos, &record_key(key, pos.slot)).unwrap());
        self.keys.pop();
        Some(pos.slot)
    }
}

impl Store {
    fn scoped_keys(&self, scope: Scope, walk: bool, visits: &mut u64) -> Vec<Key> {
        let keys = &self.keys.keys;
        let range = k::rc_key_span(keys, Users::scope(ScopeKey(scope)), walk).unwrap();
        *visits += u64::from(range.visits);
        keys[range.start as usize..range.end as usize]
            .iter()
            .map(|k| {
                let row = self.rows[k.slot as usize].as_ref().expect("a live key");
                (row.scope, row.owner.clone(), row.part)
            })
            .collect()
    }
}
