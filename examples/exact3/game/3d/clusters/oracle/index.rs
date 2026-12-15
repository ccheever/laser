fn key_words(view: Option<ViewId>, owner: &Owner, part: u32, pool: &mut Vec<u8>) -> [u32; 8] {
    let (tag, a, b, key) = match owner {
        Owner::Entity(e) => (0, e.index, e.generation, &[][..]),
        Owner::Instance { scope, key } => (1, scope.0, scope.1, key.as_ref()),
    };
    let offset = pool.len() as u32;
    pool.extend(key);
    [
        view.is_some() as u32,
        view.map_or(0, |v| v.0),
        tag,
        a,
        b,
        offset,
        key.len() as u32,
        part,
    ]
}
fn owner(i: u32) -> Owner {
    if i % 3 == 0 {
        return Owner::Entity(exact_game_core::Entity {
            index: i / 9,
            generation: i % 9,
        });
    }
    let key = match i {
        1 => vec![0],
        2 => vec![0, 0],
        4 => vec![0, 0, 255],
        5 => vec![0, 0, 254],
        _ => vec![i as u8, 255, 0],
    };
    Owner::Instance {
        scope: if i <= 5 {
            (0, u32::MAX)
        } else {
            (i % 4, i % 5)
        },
        key: key.into(),
    }
}
fn index_cases() {
    let mut s = Lamps::default();
    let mut out = Vec::new();
    let mut steps = 0u32;
    let mut step = |scope: Option<ViewId>, requests: Vec<(u32, u32, bool)>| {
        let old = s
            .rows
            .iter()
            .map(|e| e.as_ref().map(|v| v.0.clone()))
            .collect::<Vec<_>>();
        let mut ops = Vec::new();
        let mut pool = vec![];
        let mut input = vec![];
        let mut keys = vec![];
        let mut ids = vec![];
        let mut vals = vec![];
        for &(id, kind, set) in &requests {
            let o = owner(id);
            let part = if kind == 1 {
                producer::LAMP_PART
            } else {
                producer::SPOT_PART
            };
            keys.extend(key_words(scope, &o, part, &mut pool));
            ids.push((scope, o, part));
            let angle = Spot::new(
                [1., 0.5, id as f32 * 0.01],
                (steps + 1) as f32,
                id as f32 + 0.5,
                0.3,
                0.9,
            );
            vals.push(angle);
            let l = angle.lamp;
            if set {
                input.push(kind);
                input.extend(l.colour.map(f32::to_bits));
                input.extend([l.intensity, l.range, angle.inner, angle.outer].map(f32::to_bits));
            } else {
                input.extend([0; 8]);
            }
        }
        let mut changes = Changes::default();
        for ((key, v), &(_, kind, set)) in ids.iter().zip(&vals).zip(&requests) {
            if kind == 1 {
                changes.lamps.push((&key.1, set.then_some(&v.lamp)));
            } else {
                changes.spots.push((&key.1, set.then_some(v)));
            }
        }
        assert_eq!(
            observe(
                &mut s,
                &changes,
                &mut Records {
                    scope,
                    ops: &mut ops
                }
            ),
            0
        );
        let mut put = |n: u32| out.extend(n.to_le_bytes());
        put(requests.len() as u32);
        put(pool.len() as u32);
        for word in keys.into_iter().chain(input) {
            put(word);
        }
        for key in &ids {
            put(ops
                .iter()
                .find(|(o, p, _)| *o == key.1 && *p == key.2)
                .map_or(0, |e| if e.2.is_some() { 2 } else { 1 }));
        }
        put(s.rows.len() as u32);
        put(s.live as u32);
        for (_, slot) in &s.by_key {
            put(*slot as u32);
        }
        for row in &s.rows {
            if let Some((key, (l, cone, _))) = row {
                let ordinal = old
                    .iter()
                    .position(|v| v.as_ref() == Some(key))
                    .unwrap_or_else(|| old.len() + ids.iter().position(|k| k == key).unwrap());
                put((ordinal + 1) as u32);
                let mut content = vec![];
                for w in key_words(key.0, &key.1, key.2, &mut content) {
                    put(w);
                }
                for v in l
                    .colour
                    .into_iter()
                    .chain([l.intensity, l.range, cone[0], cone[1]])
                {
                    put(v.to_bits());
                }
                for byte in content {
                    put(byte as u32);
                }
            } else {
                put(0);
            }
        }
        out.extend(pool);
        steps += 1;
    };
    step(None, vec![]);
    step(None, (0..64).rev().map(|i| (i, 1, true)).collect());
    step(None, (0..48).map(|i| (i, 1, false)).collect());
    step(
        None,
        vec![
            (0, 1, true),
            (1, 1, true),
            (8, 1, false),
            (59, 1, true),
            (59, 2, true),
        ],
    );
    step(None, vec![(0, 1, false), (1, 1, false), (49, 1, false)]);
    step(
        Some(ViewId(0)),
        vec![(59, 1, true), (50, 1, true), (59, 2, true)],
    );
    step(
        Some(ViewId(u32::MAX)),
        vec![(59, 1, true), (50, 1, true), (59, 2, true)],
    );
    step(
        None,
        (48..64)
            .map(|i| (i, 1, false))
            .chain([(59, 2, false)])
            .collect(),
    );
    for v in [0, u32::MAX] {
        step(
            Some(ViewId(v)),
            vec![(59, 1, false), (50, 1, false), (59, 2, false)],
        );
    }
    step(
        None,
        vec![(1, 1, true), (2, 1, true), (4, 1, true), (58, 2, true)],
    );
    step(None, vec![(58, 1, true)]);
    step(
        None,
        vec![
            (1, 1, false),
            (2, 1, false),
            (4, 1, false),
            (58, 1, false),
            (58, 2, false),
        ],
    );
    step(None, (0..68).rev().map(|i| (i, 1, true)).collect());
    step(None, (0..51).map(|i| (i, 1, false)).collect());
    step(None, vec![(65, 1, true), (68, 1, true), (65, 2, true)]);
    let mut bytes = steps.to_le_bytes().to_vec();
    bytes.extend(out);
    std::fs::write("index.bin", bytes).unwrap();
}
