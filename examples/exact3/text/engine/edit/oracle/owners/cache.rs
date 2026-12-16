include!("unit/unit.rs");
fn main() {
    let mut s = host::Session::new(1).unwrap();
    s.create(0).unwrap();
    let mut output = [0; 10];
    let mut window = [0; 7];
    let mut where_at = [0; 3];
    let key = [1; 11];
    let none = u32::MAX;
    let mut frame = [0; 12];
    assert_eq!(s.request(0).unwrap(), none);
    assert!(!s.seed(0, &mut [0; 11]).unwrap());
    assert_eq!(s.frame(0, 0, 1, 2, 4, 0, 1, 3, 0, 0, 0, 0).unwrap(), none);
    assert_eq!(
        s.frame(0, none, 1, 2, 4, 2, 1, 3, 0, 0, 0, 0).unwrap(),
        none
    );
    assert_eq!(
        s.frame(0, none, 1, 2, 4, 1, 2, 3, 0, 0, 0, 0).unwrap(),
        none
    );
    assert_eq!(s.frame(0, none, 1, 2, 4, 0, 1, 3, 0, 0, 0, 0).unwrap(), 0);
    assert_eq!(s.frame(0, none, 1, 2, 4, 0, 1, 3, 0, 0, 0, 0).unwrap(), 0);
    assert_eq!(s.frame(0, 0, 1, 2, 4, 0, 1, 3, 0, 0, 0, 0).unwrap(), 1);
    assert!(!s.read_frame(0, 1, &mut [0; 6]).unwrap());
    assert!(!s.read_frame(0, 2, &mut frame).unwrap());
    assert!(s.read_frame(0, 1, &mut frame).unwrap());
    assert_eq!(frame, [0, 1, 2, 3, 4, 0, 1, 0, 0, 0, 0, 0]);
    for i in 1..7 {
        let mut f = frame;
        f[i] ^= 1;
        assert_eq!(
            s.frame(
                0,
                f[0],
                f[1],
                f[2],
                f[4] as u64,
                f[5],
                f[6],
                f[3],
                0,
                0,
                0,
                0
            )
            .unwrap(),
            1 + i as u32
        );
    }
    assert_eq!(
        s.frame(0, none, 1, 2, 0, 0, 0, 13, 5, 0, 0, 0).unwrap(),
        none
    );
    assert_eq!(
        s.frame(0, none, 1, 2, 0, 0, 0, 14, 0, 0, 0, 0).unwrap(),
        none
    );
    for (tag, bits, lo, hi, exp) in [
        (13, 4, 0, 0, 0),
        (11, 0, 1, 2, u32::MAX),
        (11, 0, 0, 2, u32::MAX),
        (11, 0, 1, 3, u32::MAX),
        (11, 0, 1, 2, 0),
        (9, 0x80000000, 0, 0, 0),
        (10, 0x7fc00123, 0, 0, 0),
        (10, 1, 0, 0, 0),
        (9, 0x7f800000, 0, 0, 0),
        (9, 0xff800000, 0, 0, 0),
        (8, 0, 0, 0, 0),
        (12, 1, 0, 0, 0),
    ] {
        let id = s
            .frame(0, none, 9, 10, u64::MAX, 0, 1, tag, bits, lo, hi, exp)
            .unwrap();
        assert_ne!(id, none);
        assert!(s.read_frame(0, id, &mut frame).unwrap());
        assert_eq!(
            frame,
            [none, 9, 10, tag, none, 0, 1, bits, lo, hi, exp, none]
        );
        assert_eq!(
            s.frame(0, none, 9, 10, u64::MAX, 0, 1, tag, bits, lo, hi, exp)
                .unwrap(),
            id
        );
    }
    assert!(!s.locate(0, 0, &mut where_at).unwrap());
    assert!(!s.policy(0, true).unwrap());
    assert_eq!(s.settle(0).unwrap(), -1);
    assert!(!s.refuse(0, b"xx").unwrap());
    assert_eq!(s.prepare(0).unwrap(), none);
    assert_eq!(s.candidate(0, 0, 1).unwrap(), none);
    assert!(!s.accept(0, 1, 1, 0, &key).unwrap());
    assert!(!s.save(0, 0, 1, 0, 1, 0, 0, &key).unwrap());
    assert!(!s.window(0, b"", &mut window).unwrap());
    assert!(!s.commit(0, b"", &mut output).unwrap());
    let original = b"abcdefghij";
    assert!(s.open(0, original, 7, true, false).unwrap());
    assert!(!s.open(0, b"x", 9, true, true).unwrap());
    assert_eq!(s.epoch(0).unwrap(), 7);
    assert_eq!(s.length(0).unwrap(), 10);
    assert_eq!(s.prepare(0).unwrap(), 0);
    assert_eq!(s.prepare(0).unwrap(), none);
    assert!(!s.save(0, 0, 1, 0, 1, 0, 0, &[0; 2]).unwrap());
    for i in 0..10 {
        assert!(s.save(0, i, i + 1, i, i + 1, i, i as i32, &key).unwrap());
    }
    assert_eq!(s.settle(0).unwrap(), 0);
    assert!(!s.commit(0, b"", &mut [0; 9]).unwrap());
    assert!(s.commit(0, b"", &mut output).unwrap());
    assert_eq!(s.reclaim(0).unwrap(), none);
    assert!(s.balance(0, true).unwrap());
    assert!(!s.locate(0, 3, &mut [0; 2]).unwrap());
    assert!(s.locate(0, 3, &mut where_at).unwrap());
    assert_eq!(where_at, [0, 3, 3]);
    let changed = b"xyzbcdefghij";
    for i in 0..3 {
        let local = i != 0;
        assert_eq!(
            s.begin(0, 8, 0, 1, 8, 3, 0, 1, true, 1, false, local, 5, false, false)
                .unwrap(),
            -1
        );
        assert_eq!(
            s.begin(0, 8, 0, 1, 10, 3, 0, 1, true, 1, false, local, 5, false, false)
                .unwrap(),
            12
        );
        assert_eq!(
            s.begin(0, 8, 0, 1, 10, 3, 0, 1, true, 1, false, local, 5, false, false)
                .unwrap(),
            -1
        );
        assert!(!s.window(0, original, &mut window).unwrap());
        assert!(!s.window(0, changed, &mut [0; 6]).unwrap());
        assert!(s.window(0, changed, &mut window).unwrap());
        assert_eq!(
            window,
            [0, 0, 0, 0, if local { 7 } else { 12 }, 0, (!local) as u32]
        );
        assert!(!s.window(0, changed, &mut window).unwrap());
        let mut loaded = [0; 11];
        assert!(s.seed(0, &mut loaded).unwrap());
        assert_eq!(loaded, key);
        assert!(!s.seed(0, &mut [0; 10]).unwrap());
        let ticket = s.request(0).unwrap();
        assert_ne!(ticket, none);
        assert_eq!(s.request(0).unwrap(), none);
        assert!(!s.reply(0, ticket + 1, true).unwrap());
        assert!(s.reply(0, ticket, false).unwrap());
        assert!(!s.reply(0, ticket, true).unwrap());
        if !local {
            assert!(s.refuse(0, changed).unwrap());
            assert_eq!(s.length(0).unwrap(), 10);
            assert_eq!(s.epoch(0).unwrap(), 7);
            continue;
        }
        let core = s.prepare(0).unwrap();
        assert_eq!(core, i);
        assert!(s.save(0, 0, 4, 0, 4, 0, 0, &[]).unwrap());
        if i == 1 {
            assert_eq!(s.settle(0).unwrap(), 1);
            assert_eq!(s.reclaim(0).unwrap(), core);
            assert_eq!(s.reclaim(0).unwrap(), none);
            assert!(s.window(0, changed, &mut window).unwrap());
            assert_eq!(window[4], 12);
            assert!(s.refuse(0, original).unwrap());
            continue;
        }
        for _ in 0..5 {
            let id = s.request(0).unwrap();
            assert_eq!(s.settle(0).unwrap(), -1);
            assert!(s.reply(0, id, true).unwrap());
            assert!(!s.reply(0, id, true).unwrap());
        }
        assert_eq!(s.candidate(0, 0, 4).unwrap(), 2);
        assert!(!s.accept(0, 2, 4, 3, &[]).unwrap());
        assert!(!s.accept(0, 2, 4, 3, &[0; 11]).unwrap());
        let mut bad = key;
        for id in [none, 0, 2, 3, 4, 5, 6, 7, 800] {
            bad[4] = id;
            assert!(!s.accept(0, 2, 4, 3, &bad).unwrap());
        }
        assert!(!s.accept(0, 99, 4, 3, &key).unwrap());
        assert!(s.accept(0, 2, 4, 3, &key).unwrap());
        assert_eq!(s.settle(0).unwrap(), 0);
        assert!(!s.commit(0, original, &mut output).unwrap());
        assert!(s.commit(0, changed, &mut output).unwrap());
        assert_eq!(output, [0, 2, 2, 2, 1, 4, 3, 5, 0, 1]);
        assert_eq!(s.epoch(0).unwrap(), 8);
        let mut bytes = [0; 12];
        assert!(s.snapshot(0, &mut bytes).unwrap());
        assert_eq!(&bytes, changed);
        assert!(s.policy(0, false).unwrap());
        assert!(s.policy(0, true).unwrap());
        assert_eq!(s.prepare(0).unwrap(), 3);
        assert_eq!(s.settle(0).unwrap(), 0);
        assert!(s.commit(0, b"", &mut output).unwrap());
        assert_eq!(s.epoch(0).unwrap(), 8);
        assert_eq!(s.length(0).unwrap(), 12);
        assert_eq!(s.reclaim(0).unwrap(), 3);
        assert_eq!(s.reclaim(0).unwrap(), 0);
        assert_eq!(s.reclaim(0).unwrap(), 2);
        assert_eq!(s.reclaim(0).unwrap(), none);
    }

    for tag in [9, 10] {
        let bits = [
            0, 0x80000000, 1, 0x7fc12345, 0x7f800000, 0xff800000, 0x3f800000,
        ];
        for a in bits {
            for b in bits {
                let mut s = host::Session::new(1).unwrap();
                s.create(0).unwrap();
                let mut k = key;
                k[4] = s.frame(0, none, 1, 2, 3, 0, 0, tag, a, 0, 0, 0).unwrap();
                assert!(s.open(0, original, 7, true, false).unwrap());
                assert_eq!(s.prepare(0).unwrap(), 0);
                for i in 0..10 {
                    assert!(s.save(0, i, i + 1, i, i + 1, i, 0, &k).unwrap());
                }
                assert_eq!(s.settle(0).unwrap(), 0);
                assert!(s.commit(0, original, &mut output).unwrap());
                assert_eq!(
                    s.begin(0, 8, 0, 1, 10, 3, 0, 1, true, 1, false, true, 5, false, false)
                        .unwrap(),
                    12
                );
                assert!(s.window(0, changed, &mut window).unwrap());
                assert_eq!(s.prepare(0).unwrap(), 1);
                k[4] = s.frame(0, none, 1, 2, 3, 0, 0, tag, b, 0, 0, 0).unwrap();
                assert_eq!(
                    s.accept(0, 2, 4, 3, &k).unwrap(),
                    f32::from_bits(a) == f32::from_bits(b)
                );
            }
        }
    }
}
