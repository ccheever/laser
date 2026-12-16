type ScopedOwner = (Scope, Owner);

// Backing allocations only. K edits the digest directory, retained rows,
// key bytes, claim counts and pending links.
#[derive(Default)]
struct Owners {
    directory: Vec<u64>,
    book: k::RcStorageBook,
    rows: Vec<k::RcStorageClaim>,
    names: Vec<k::RcStorageKey>,
    bytes: Vec<Vec<u8>>,
}

fn owner_columns(key: &ScopedOwner) -> (u64, u32, u32, u32, &[u8]) {
    let view = ScopeKey(key.0).pack();
    match &key.1 {
        Owner::Entity(e) => (view, 0, e.index, e.generation, &[]),
        Owner::Instance { scope: (a, b), key } => (view, 1, *a, *b, key.as_ref()),
    }
}

impl Owners {
    fn locate(&self, key: &ScopedOwner) -> (u32, u32, u32) {
        let (view, kind, a, b, bytes) = owner_columns(key);
        let digest = k::rc_owner_bucket(view, kind, a, b, bytes).unwrap();
        let mut at = k::rc_storage_find(&self.directory, digest).unwrap();
        loop {
            let id = k::rc_storage_candidate(&self.directory, digest, at).unwrap();
            if id == 0 {
                return (digest, at, 0);
            }
            let index = id as usize - 1;
            let name = &self.names[index];
            let cmp = k::rc_storage_compare(
                name,
                &self.bytes[index],
                name.view,
                view,
                0,
                kind,
                a,
                b,
                bytes,
                0,
            )
            .unwrap();
            assert_ne!(cmp, 2);
            if cmp == 0 {
                return (digest, at, id);
            }
            at += 1;
        }
    }

    fn bind(&mut self, digest: u32, at: u32, key: &ScopedOwner, slot: u32) {
        if self.book.free == 0 {
            self.rows.push(Default::default());
            self.names.push(Default::default());
            self.bytes.push(Vec::new());
        }
        self.directory.push(0);
        let id = k::rc_storage_bind(
            &mut self.book,
            &mut self.rows,
            &mut self.directory,
            digest,
            at,
            slot,
        )
        .unwrap();
        assert_ne!(id, 0);
        let (v, t, a, b, s) = owner_columns(key);
        let dst = &mut self.bytes[id as usize - 1];
        dst.resize(s.len(), 0);
        assert!(k::rc_storage_keep(&mut self.names, id - 1, dst, v, t, a, b, s).unwrap());
    }
    fn forget(&mut self, id: u32) {
        assert!(k::rc_storage_drop(&mut self.names, id - 1).unwrap());
        self.bytes[id as usize - 1] = Vec::new();
    }
    fn change(&mut self, at: u32, id: u32, acquire: bool) -> u64 {
        let action = k::rc_storage_use(
            &mut self.book,
            &mut self.rows,
            &mut self.directory,
            at,
            id,
            acquire,
        )
        .unwrap();
        assert_ne!(action, u64::MAX);
        if action >> 32 != 0 {
            self.directory.pop();
        }
        if action >> 32 == 2 {
            self.forget(id);
        }
        action
    }
    fn taken(&mut self) -> Vec<ScopedOwner> {
        let mut output = Vec::with_capacity(self.book.pending as usize);
        while self.book.pending != 0 {
            let action = k::rc_owner_drain(&mut self.book, &mut self.rows).unwrap();
            assert_ne!(action, 0);
            let id = action as u32;
            let i = id as usize - 1;
            let n = self.names[i];
            let owner = match n.tag {
                1 => Owner::Entity(exact_game_core::Entity {
                    index: n.first,
                    generation: n.second,
                }),
                2 => Owner::Instance {
                    scope: (n.first, n.second),
                    key: self.bytes[i].as_slice().into(),
                },
                _ => unreachable!(),
            };
            output.push((ScopeKey::unpack(n.view).0, owner));
            if action >> 32 != 0 {
                self.forget(id);
            }
        }
        output
    }
}
