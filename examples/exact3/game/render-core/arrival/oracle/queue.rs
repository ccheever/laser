pub fn traces() {
    let mut seed = 712;
    let keys: Vec<Rc<dyn Any>> = (0..5).map(|_| Rc::new(()) as Rc<dyn Any>).collect();
    for trial in 0..24 {
        let mut q = Shelves::default();
        let mut v = vec![32];
        for i in 0..32 {
            seed = u32::wrapping_add(u32::wrapping_mul(seed, 1664525), 1013904223);
            let (key, token, owner, op) = match i {
                0..=4 => (trial % 5, i, i % 2, 0),
                5 => (trial % 5, 1, 1, 0),
                6 => (trial % 5, 1, 1, 1),
                7 => (trial % 5, 4, 0, 1),
                8 => (trial % 5, 2, 0, 2),
                9 => (trial % 5, 0, 0, 3),
                _ => (
                    seed % 5,
                    (seed >> 8) % 5,
                    (seed >> 16) % 3,
                    (seed >> 28) % 6,
                ),
            };
            let scope = match key {
                0 => None,
                1 => Some(exact_game_core::ViewId(u32::MAX)),
                _ => Some(exact_game_core::ViewId(key - 2)),
            };
            let shelf = &keys[token as usize];
            let hit = q.contains(owner, scope, shelf);
            match op {
                1 => {
                    q.forget(Some(owner), scope, Some(shelf));
                }
                2 => {
                    q.forget(Some(owner), scope, None);
                }
                3 => {
                    q.forget(None, scope, None);
                }
                _ if !hit => q.push(Waiting {
                    scope,
                    owner,
                    shelf: shelf.clone(),
                    ready: Box::new(|| false),
                }),
                _ => {}
            }
            let packed = |s: Scope| s.map_or(0, |id| id.0 as u64 + 1);
            v.extend([
                packed(scope) as u32,
                (packed(scope) >> 32) as u32,
                token,
                owner,
                op,
                hit as u32,
                q.scopes.len() as u32,
            ]);
            let pending = q
                .scopes
                .values()
                .flatten()
                .filter(|w| w.owner == owner)
                .collect::<Vec<_>>();
            v.push(pending.len() as u32);
            for w in pending {
                v.extend([packed(w.scope) as u32, (packed(w.scope) >> 32) as u32]);
            }
            for w in q.scopes.values().flatten() {
                v.extend([
                    w.owner,
                    keys.iter()
                        .position(|key| Rc::ptr_eq(key, &w.shelf))
                        .unwrap() as u32,
                ]);
            }
            v.push(u32::MAX);
        }
        super::row("queue", v);
    }
}
