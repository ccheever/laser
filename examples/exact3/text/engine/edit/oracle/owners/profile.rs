include!("unit/unit.rs");
fn main() {
    let mut s = host::Session::new(6).unwrap();
    for i in 0..6 {
        s.create(i).unwrap();
    }
    let mut dst = [0; 6];
    let none = u32::MAX;
    assert!(!s.cells(0, &[0]).unwrap());
    assert!(!s.tables(0, &[1], &[], &[], &[], &[]).unwrap());
    assert!(!s.cells(1, &[1, 2, 0, 1, 97, 0, 0]).unwrap());
    assert!(!s.cells(2, &[0, 1, 0, 1, 0xd800, 0, 0]).unwrap());
    assert!(!s.cells(3, &[0, 1, 0, 1, 97, 127, 0]).unwrap());
    assert!(!s.tables(4, &[1, 1, 0], &[], &[], &[], &[]).unwrap());
    assert!(!s.tables(5, &[], &[], &[], &[], &[0]).unwrap());
    assert!(s
        .cells(0, &[0, 1, 0, 1, 97, 3, 0, 1, 2, 1, 2, 98, 2, 1])
        .unwrap());
    assert!(s
        .tables(
            0,
            &[0, 2, 75],
            &[0, 1, 2],
            &[1],
            &[1],
            &[none, 0, 2, 0, 1, 2]
        )
        .unwrap());
    assert_eq!(s.parent(0, 2).unwrap(), none);
    assert!(!s.retain(0, 4, &[], &[]).unwrap());
    assert!(!s.retain(0, 2, &[], &[]).unwrap());
    assert!(!s.retain(0, 3, &[1], &[]).unwrap());
    assert_eq!(s.checkpoint(0, b"ab", 1, 2, true, &mut dst).unwrap(), -1);
    assert!(s.retain(0, 2, &[2], &[0, 1, 2]).unwrap());
    assert_eq!(s.parent(0, 1).unwrap(), 0);
    assert_eq!(s.expand(0, 0, 0, 1, false).unwrap(), 2);
    assert_eq!(s.checkpoint(0, b"ab", 1, 2, true, &mut dst).unwrap(), 0);
    assert_eq!(dst, [0, 0, 75, 2, 3, 0]);
    for (tag, words, offsets, wanted) in [
        (0, vec![], vec![0, 1], -1),
        (1, vec![], vec![0, 1], 0),
        (1, vec![], vec![0, 2], -1),
        (2, vec![1], vec![0, 1], -1),
        (3, vec![2, 0], vec![0, 1], 0),
        (3, vec![1, 0], vec![0, 1], -1),
    ] {
        let mut s = host::Session::new(1).unwrap();
        s.create(0).unwrap();
        assert!(s
            .cells(0, &[0, 1, 0, 1, 97, 3, 0, 1, 2, 1, 2, 98, 2, 1])
            .unwrap());
        assert!(s
            .tables(
                0,
                &[0, 2, 75],
                &[0, 1, 2],
                &[1],
                &[1],
                &[none, 0, 2, 0, 1, 2, none, 2, 3]
            )
            .unwrap());
        assert!(s.retain(0, tag, &words, &offsets).unwrap());
        assert!(!s.retain(0, 1, &[], &[]).unwrap());
        assert_eq!(
            s.checkpoint(0, b"ab", 1, 2, true, &mut dst).unwrap(),
            wanted
        );
    }
    for boxes in [
        &[0, 0, 1][..],
        &[none, 3, 2],
        &[none, 1, 3, 0, 0, 1],
        &[none, 0, 3, 0, 2, 1, none, 3, 4],
    ] {
        let mut s = host::Session::new(1).unwrap();
        s.create(0).unwrap();
        assert!(!s.tables(0, &[], &[], &[], &[], boxes).unwrap());
    }
}
