fn compare_members(seed: &mut u64, n: u32) -> String {
    let mut live = Default::default();
    let mut prev = Default::default();
    let mut other = Live::new();
    let mut cache = Styles::default();
    let mut got = Vec::new();
    let mut expected = Vec::new();
    let scene = crate::Snapshot::default();
    let mut full = 0;
    let mut retained = 0;
    let mut purged = 0;
    for i in 0..n {
        let id = roll(seed) % 8;
        let secondary = roll(seed) % 8;
        let entry = if i % 3 == 0 { id } else { secondary };
        let key = (31, [i, id, u32::MAX, 0x80000000, 0, secondary]);
        // A stale style can remain in the cache after a scene change.
        std::collections::HashMap::insert(&mut prev, id, key);
        cache.insert(id, key);
        let updates = [
            (id, if i % 5 == 0 { "" } else { "tap" }.to_owned()),
            (entry, if i % 7 == 0 { "✧" } else { "" }.to_owned()),
        ];
        let whole = roll(seed) & 7 == 0;
        let tombstones = [roll(seed) % 8, secondary];
        let split = (roll(seed) % 3) as usize;
        let (gone, removed) = tombstones.split_at(split);
        let updates = &updates[..(roll(seed) % 3) as usize];
        full += u32::from(whole);
        expected.clear();
        got.clear();
        crate::gestures::encode_gesture_tail(
            &mut expected,
            whole,
            removed,
            updates,
            gone,
            &mut live,
            &mut prev,
            &scene,
        );
        replacement(
            &mut got, whole, removed, updates, gone, &mut other, &mut cache, &scene,
        );
        assert_eq!(got, expected, "frame {i}");
        assert!(
            node_index(&other, &[]).0.iter().eq(live.iter()),
            "nodes {i}"
        );
        for key in 0..8 {
            assert_eq!(
                cache.get(&key),
                prev.get(&key).copied(),
                "frame {i} key {key}"
            );
        }
        retained += u32::from(!live.is_empty());
        purged += u32::from(!prev.contains_key(&id));
    }
    format!("membership {n} {full} {retained} {purged}\n")
}
