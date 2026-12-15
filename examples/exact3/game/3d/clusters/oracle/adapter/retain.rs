// The key column and an opaque render-core cache are the only typed
// loans. K publishes the origin of each cache after a successful sync.
fn write_key(key: &RowKey, keys: &mut Vec<u32>, bytes: &mut Vec<u8>) {
    let (view, o, part) = key;
    let (kind, a, b, content) = match o {
        Owner::Entity(e) => (0, e.index, e.generation, &[][..]),
        Owner::Instance { scope, key } => (1, scope.0, scope.1, key.as_ref()),
    };
    keys.extend([
        view.is_some() as u32,
        view.map_or(0, |v| v.0),
        kind,
        a,
        b,
        bytes.len().try_into().unwrap(),
        content.len().try_into().unwrap(),
        *part,
    ]);
    bytes.extend(content);
}
impl Lamps {
    fn sync(&mut self, c: &Changes<'_>, out: &mut Records<'_>) {
        let (entries, rows) = admitted(c);
        let mut keys = vec![];
        let mut bytes = vec![];
        let mut actions = vec![0; entries.len()];
        let scope = out.view();
        for &(o, part) in &entries {
            write_key(&(scope, o.clone(), part), &mut keys, &mut bytes);
        }
        let old = self.loans.len().try_into().unwrap();
        let words = g3_native::g3_lamp_words(old, entries.len().try_into().unwrap()).unwrap();
        assert_ne!(words, 0);
        self.bank.resize(words as usize, 0);
        self.pool.resize(self.bank[2] as usize + bytes.len(), 0);
        assert!(g3_native::g3_lamp_sync(
            &keys,
            &bytes,
            &rows,
            &mut self.bank,
            &mut self.pool,
            &mut actions
        )
        .unwrap());
        self.loans.extend(
            entries
                .iter()
                .map(|&(o, part)| Some(((scope, o.clone(), part), FramePosePair::default()))),
        );
        let mut next = Vec::with_capacity(self.bank[0] as usize);
        for slot in self.bank[3..].chunks_exact(18).take(self.bank[0] as usize) {
            next.push(match slot[0] {
                0 => None,
                token => Some(self.loans[token as usize - 1].take().unwrap()),
            });
        }
        self.loans = next;
        for ((&(owner, part), &op), v) in entries.iter().zip(&actions).zip(rows.chunks_exact(8)) {
            match op {
                0 => {}
                1 => {
                    out.remove(owner, part);
                }
                2 => out.set(
                    owner,
                    part,
                    Draw::new(CLASS << 56).told_pose().words([v[7], 0]),
                ),
                _ => unreachable!(),
            }
        }
    }
}
