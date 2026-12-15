fn map_event(words: &[u64]) {
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new().create(true).append(true)
        .open("ergonomics.txt").unwrap();
    let values = words.iter().map(u64::to_string).collect::<Vec<_>>();
    writeln!(f, "{}", values.join(" ")).unwrap();
}

fn retained(map: &PagedMap<u32, u64>) {
    map_event(&[map.len() as u64, map.digest(true), map.digest(false)]);
    for (key, value) in map.iter() { map_event(&[u64::from(*key), *value]); }
}

#[test]
fn wide_values() {
    let high = 1u64 << 48;
    let mut map = PagedMap::<u32, u64>::new();
    for k in 0..35 { map.insert(k, high + u64::from(k) * 10); }
    let before = map.clone();
    map.directory_work().reset();
    assert!(map.update(&13, |v| *v += 7));
    assert!(!map.update(&9999, |_| panic!("unexpected update")));
    let mut changed = Vec::new();
    map.changes(&before, |k| changed.push(k));
    assert_eq!(changed, [13]);
    map_event(&[35, 13, high, *before.get(&13).unwrap(), *map.get(&13).unwrap(),
        map.directory_work().counters().pages_copied() as u64,
        map.digest(true), map.digest(false), u64::from(changed[0])]);
    assert!(map.upsert(13, || panic!("existing key"), |v| *v += 3));
    assert!(!map.upsert(5000, || 50000, |_| panic!("new key")));
    map_event(&[*map.get(&13).unwrap(), *map.get(&5000).unwrap()]);
    map.retain(|k, _| *k % 2 == 0 && *k < 20);
    retained(&map);
}
