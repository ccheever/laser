include!("unit/unit.rs");
fn main() {
    // This test copy has room for eleven release entries.
    let mut s = host::Session::new(2).unwrap();
    let mut output = [0; 10];
    let mut w = [0; 7];
    let key = [1; 11];
    let bytes = b"abcdefghij";
    s.create(0).unwrap();
    assert!(s.open(0, bytes, 7, false, true).unwrap());
    for id in 0..2 {
        assert_eq!(s.prepare(0).unwrap(), id);
        assert_eq!(s.candidate(0, 0, 10).unwrap(), u32::MAX);
        for i in 0..10 {
            let k: &[u32] = if i == 0 { &[] } else { &key };
            assert!(s.save(0, i, i + 1, i, i + 1, i, 0, k).unwrap());
        }
        assert_eq!(s.settle(0).unwrap(), 0);
        assert!(s.commit(0, bytes, &mut output).unwrap());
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
                22,
                true,
                true,
                5,
                false,
                false
            )
            .unwrap(),
            10
        );
        assert!(s.window(0, bytes, &mut w).unwrap());
        assert_eq!(w[4], if id == 0 { 10 } else { 5 });
        assert!(!s.seed(0, &mut [0; 11]).unwrap());
        assert_eq!(s.candidate(0, 0, 2).unwrap(), u32::MAX);
    }
    s.create(1).unwrap();
    assert!(s.open(1, b"a", 1, false, false).unwrap());
    assert_eq!(s.prepare(1).unwrap(), 0);
    for _ in 0..12 {
        assert!(s.save(1, 0, 1, 0, 1, 0, 0, &key).unwrap());
    }
    assert_eq!(s.settle(1).unwrap(), 0);
    assert!(s.commit(1, b"", &mut output).unwrap());
    assert_eq!(
        s.begin(1, 2, 0, 1, 1, 2, 0, 1, false, 0, false, false, 1, false, false)
            .unwrap(),
        2
    );
    assert!(s.window(1, b"xy", &mut w).unwrap());
    assert_eq!(s.prepare(1).unwrap(), 1);
    assert_eq!(s.settle(1).unwrap(), 0);
    assert!(!s.commit(1, b"xy", &mut output).unwrap());
    assert_eq!(s.length(1).unwrap(), 1);
    assert_eq!(s.epoch(1).unwrap(), 1);
}
