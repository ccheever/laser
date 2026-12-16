fn check_wide() {
    let none = i64::MAX as u64;
    let m = 1u64 << 32;
    let mut dst = [0; 20];
    let mut s = host::Session::new(4).unwrap();
    for i in 0..4 {
        s.create(i).unwrap();
    }
    // Every equality in the finish and order guards is admissible.
    assert!(s.stage(0, none, none, 0).unwrap());
    assert!(s.finish(0, true).unwrap());
    assert!(s.stage(0, 0, 0, none).unwrap());
    assert_eq!(s.window(0, 0, 0, none, none, &mut dst).unwrap(), 1);
    assert_eq!((dst[1], dst[19]), (u32::MAX, 0x7fffffff));
    assert!(s.finish(0, false).unwrap());
    let f = [0; 10];
    // Fail after a successful staged prefix. Retry must clear the bank.
    assert_eq!(
        s.collect(1, b"a", b"a", 0, 1, 1, 0, &f, 0, 0, none, 1, 0)
            .unwrap(),
        0
    );
    assert_eq!(
        s.collect(1, b"", b"", none, none, 2, 2, &f, 0, 0, none, 0, 0)
            .unwrap(),
        0
    );
    assert!(!s.stage(1, 1, 1, 1).unwrap());
    assert!(s.stage(1, 0, 0, 0).unwrap());
    assert_eq!(s.window(1, 1, 0, none, none, &mut dst).unwrap(), 2);
    assert_eq!(dst[3], 2);
    // A nonempty edge is outside the insertion run even if one end matches.
    assert_eq!(
        s.collect(2, b"x", b"", m, m + 1, 9, 1, &f, 0, 0, m + 1, 0, 0)
            .unwrap(),
        0
    );
    assert!(s.stage(2, m, m, 1).unwrap());
    assert_eq!(s.window(2, 0, 0, m + 2, m + 2, &mut dst).unwrap(), 1);
    assert_eq!((dst[3], dst[2]), (0, 0));
    // The first closing edge stays to the left when the run reaches
    // its greatest depth after the two following opening edges.
    for kind in [2, 1, 1] {
        assert_eq!(
            s.collect(3, b"", b"", m, m, 5, kind, &f, 0, 0, m, 0, 0)
                .unwrap(),
            0
        );
    }
    assert!(s.stage(3, m, m, 1).unwrap());
    assert_eq!(s.window(3, 0, 0, m + 1, m + 1, &mut dst).unwrap(), 1);
    assert_eq!((dst[3], dst[0], dst[18]), (2, 0, 1));
}
