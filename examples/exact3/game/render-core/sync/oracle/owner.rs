include!("bindings/rcsync.rs");

fn main() {
    let mut s = host::Session::new(1).unwrap();
    s.create(0).unwrap();
    let ticket = s.take(0, 7, 0).unwrap();
    assert_eq!(ticket, 1 + (1 << 32));
    assert!(s.publish(0, 7, ticket, 1, 5, 2).unwrap());
    assert!(s.visible(0, 7, ticket, 5).unwrap());
    assert!(s.forget(0, 7, ticket).unwrap());
    assert_eq!(s.post(0, true, false).unwrap(), 5);
    assert!(s.layer(0, false).unwrap());
    assert!(s.layer(0, true).unwrap());
    assert_eq!(s.remaining(0).unwrap(), u32::MAX);
    let mut row = [0; 3];
    let mut words = [0; 10];
    let mut value = [0; 10];
    let mut meta = [0; 5];
    assert_eq!(s.extent(0).unwrap(), 0);
    assert_eq!(s.subscriptions(0).unwrap(), 0);
    for (i, slot) in [0, 0x80000000, 3, 0x80000003].into_iter().enumerate() {
        words[0] = (i + 1) as u32;
        assert!(s.set(0, slot, &words).unwrap());
        assert!(s.get(0, slot, &mut value).unwrap());
        assert_eq!(value, words);
        assert_eq!(s.headers(0, slot, &mut row).unwrap(), 0);
        assert_eq!(row, [0; 3]);
        assert_eq!(
            s.change(0, slot, 1, 0, false, 7, i as u32, &[], 0, 0, true)
                .unwrap(),
            2
        );
        let link = s.headers(0, slot, &mut row).unwrap();
        assert_eq!(link, i as u32 + 1);
        assert!(s.user(0, link, &mut meta).unwrap());
        assert_eq!(meta, [1, 0, 0, 0, 0]);
        assert!(s.queue(0, link).unwrap());
    }
    assert_eq!(s.extent(0).unwrap(), 4);
    assert_eq!(s.subscriptions(0).unwrap(), 4);
    assert!(s.commit_inline(0, 1, &[8, 9, 1]).unwrap());
    assert_eq!(s.subscriptions(0).unwrap(), 5);
    assert!(s.clear_entities(0).unwrap());
    for (i, slot) in [0, 0x80000000, 3, 0x80000003].into_iter().enumerate() {
        assert!(s.get(0, slot, &mut value).unwrap());
        assert_eq!(value[0], if i % 2 == 0 { 0 } else { i as u32 + 1 });
        assert_eq!(s.headers(0, slot, &mut row).unwrap(), i as u32 + 1);
    }
    for scope in [1, 4294967296] {
        assert_eq!(
            s.change(0, 0, 1, scope, true, 2, 4, b"xy", 1, 0, true)
                .unwrap(),
            2
        );
    }
    for link in [5, 6] {
        assert!(s.queue(0, link).unwrap());
    }
    assert_eq!(s.span(0, 1, 1, false).unwrap(), 4 + (5 << 32));
    assert_eq!(s.span(0, 1, 1, true).unwrap(), 6 << 32);
    let mut owner = [0; 4];
    let mut key = [0; 2];
    assert!(s.moved(0, 4, &mut owner).unwrap());
    assert_eq!(owner, [2, 2, 4, 2]);
    assert!(s.key(0, 4, &mut key).unwrap());
    assert_eq!(&key, b"xy");
    assert!(!s.key(0, 0, &mut key).unwrap());
    assert!(s.drain(0, 0, 5).unwrap());
    assert!(!s.key(0, 1, &mut key).unwrap());
    assert!(s.drain(0, 0, 1).unwrap());
    for (a, b) in [(false, 2), (true, 1), (false, 1)] {
        assert_eq!(s.known(0, a, b, 3, b"key", 7, true).unwrap(), 2);
    }
    assert_eq!(s.known_len(0).unwrap(), 3);
    let mut known = [0u64; 4];
    assert!(s.known_row(0, 2, &mut known).unwrap());
    assert_eq!(known, [2, (1 << 32) + 3, 3, 7]);
    let mut bytes = [0u8; 3];
    assert!(s.known_key(0, 2, &mut bytes).unwrap());
    assert_eq!(&bytes, b"key");
    assert!(!s.known_key(0, 1, &mut bytes).unwrap());
    assert!(!s.known_key(0, 3, &mut bytes).unwrap());
    assert_eq!(s.remaining(0).unwrap(), u32::MAX - 5);
    assert!(!s.key(0, 4, &mut key).unwrap());
    assert!(!s.key(0, 0, &mut key).unwrap());
    assert_eq!(s.span(0, 1, 0, true).unwrap(), 0);
    s.destroy(0).unwrap();
    s.create(0).unwrap();
    assert_eq!(s.subscriptions(0).unwrap(), 0);
}
