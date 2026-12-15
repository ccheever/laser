#[test]
fn gm_compare_directory() {
    let mut slots = Slots::default();
    let mut stock = std::collections::HashMap::new();
    assert!(slots.is_empty());
    for pass in 0..4 {
        for i in 0..1024u64 {
            let key = (i.wrapping_mul(127) % 521) << 32 | (i % 7);
            if pass == 1 && i % 2 == 0 {
                let at = slots.edit(key, true);
                assert_eq!(slots.handles.get_mut(at).and_then(Option::take), stock.remove(&key));
            } else {
                assert_eq!(slots.put(key, i + pass), stock.insert(key, i + pass));
            }
            let at = slots.position(key);
            assert_eq!(slots.handles.get(at).and_then(Option::as_ref), stock.get(&key));
            assert_eq!(slots.head.live as usize, stock.len());
        }
        for (&key, value) in &stock {
            assert_eq!(slots.handles[slots.position(key)].as_ref(), Some(value));
        }
    }
    assert!(!slots.is_empty());
    slots.clear();
    assert!(slots.is_empty());
    assert_eq!(slots.put(u64::MAX, 1), None);
    assert_eq!(slots.put(0, 2), None);
    slots.take_all(|key, value| assert_eq!(value, if key == 0 { 2 } else { 1 }));
}
