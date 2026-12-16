fn check_decimals_and_geometry() {
    let mut s = host::Session::new(1).unwrap();
    let mut k = [1; 11];
    let mut w = [0; 7];
    let text = b"abcdefghij";
    s.create(0).unwrap();
    assert!(s.open(0, text, 7, false, true).unwrap());
    for id in 0..3 {
        k[4] = s.frame(0, u32::MAX, 1, 2, 3, 0, 0, 11, 0, 1, 2, 3).unwrap();
        assert_eq!(s.prepare(0).unwrap(), if id == 2 { 3 } else { id });
        for i in 0..10 {
            assert!(s.save(0, i, i + 1, i, i + 1, i, 0, &k).unwrap());
        }
        assert_eq!(s.settle(0).unwrap(), 0);
        assert!(s.commit(0, text, &mut [0; 10]).unwrap());
        while s.reclaim(0).unwrap() != u32::MAX {}
        assert!(!s.locate(0, 1, &mut [0; 2]).unwrap());
        let revision = if id == 2 { 4 } else { 3 };
        assert_eq!(
            s.begin(
                0,
                8 + u64::from(id),
                0,
                1,
                10,
                1,
                0,
                1,
                true,
                revision,
                true,
                true,
                5,
                false,
                false
            )
            .unwrap(),
            10
        );
        assert!(!s.locate(0, 1, &mut [0; 3]).unwrap());
        assert!(s.window(0, text, &mut w).unwrap());
        assert_eq!(w[4], if id == 1 { 5 } else { 10 });
        if id == 1 {
            assert_eq!(s.prepare(0).unwrap(), 2);
            for (lo, hi, exp) in [(0, 2, 3), (1, 0, 3), (1, 2, 0)] {
                k[4] = s
                    .frame(0, u32::MAX, 1, 2, 3, 0, 0, 11, 0, lo, hi, exp)
                    .unwrap();
                assert!(!s.accept(0, 2, 2, 0, &k).unwrap());
            }
            assert_eq!(s.settle(0).unwrap(), 1);
            while s.reclaim(0).unwrap() != u32::MAX {}
            assert!(s.window(0, text, &mut w).unwrap());
        }
    }
}
