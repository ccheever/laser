pub fn fragment_case(x: u32, y: u32, bits: u32) {
    let arena = el::FragmentArena::default();
    let unit = |v: u32| LayoutUnit::from_raw(v as i32);
    let key = |i: u32| NodeKey {
        index: x.wrapping_add(i & 1),
        generation: y.wrapping_add(i >> 1),
    };
    let keys = vec![(key(0), 11), (key(1), u32::MAX - 1), (key(2), 17)];
    let edge = |id, a, b| el::PlacedChild {
        fragment: id,
        offset: el::LayoutPoint {
            x: unit(a),
            y: unit(b),
        },
    };
    let row = |k, a, b, children: Vec<el::PlacedChild>| {
        arena.insert(el::Fragment {
            node: key(k),
            size: el::LayoutSize {
                width: unit(a),
                height: unit(b),
            },
            children: children.into(),
            ..Default::default()
        })
    };
    let bottom = row(if bits & 1 == 0 { 1 } else { 2 }, x, y, vec![]);
    let left = row(2, y, x, vec![edge(bottom, y, x)]);
    let right = row(1, x ^ y, y ^ 17, vec![]);
    let children = match bits % 4 {
        0 => vec![],
        1 => vec![edge(left, x, y)],
        2 => vec![edge(left, x, y), edge(right, y, x)],
        _ => vec![edge(right, y, x), edge(left, x, y)],
    };
    let root = row(if bits & 4 == 0 { 0 } else { 3 }, y, x, children);
    let mut frames = HashMap::new();
    walk_fragments(
        &arena,
        root,
        0.,
        0.,
        &keys.iter().copied().collect(),
        &mut frames,
    );
    let s = crate::fragment_loan::pack(&arena, root, &keys);
    let mut wanted = vec![];
    for (_, view) in keys {
        if let Some(f) = frames.get(&view) {
            wanted.extend(view.to_le_bytes());
            for v in [f.x, f.y, f.width, f.height] {
                wanted.extend(v.to_le_bytes());
            }
        }
    }
    crate::vector("fragments", &s, &wanted);
}
