include!("unit/unit.rs");
fn main() {
    // Limit the backing allocations to force each publication boundary.
    let mut s = host::Session::new(5).unwrap();
    let mut dst = [0; 6];
    for i in 0..5 {
        s.create(i).unwrap();
    }
    assert!(!s.tables(0, &[], &[], &[], &[], &[u32::MAX, 0, 1]).unwrap());
    assert!(s.tables(1, &[0, 2, 75], &[], &[], &[], &[]).unwrap());
    assert!(!s.retain(1, 3, &[1, 2], &[]).unwrap());
    assert!(s.tables(2, &[0, 2, 75], &[], &[], &[], &[]).unwrap());
    assert!(!s.retain(2, 1, &[], &[0, 1]).unwrap());
    for id in [3, 4] {
        assert!(s
            .cells(
                id,
                &[0, 1, 0, 1, 97, 0, u32::MAX, 1, 2, 1, 2, 98, 0, u32::MAX]
            )
            .unwrap());
        assert!(s
            .tables(id, &[id - 3, 2, 75], &[0, 1, 2], &[1], &[1], &[])
            .unwrap());
        assert!(s.retain(id, 0, &[], &[]).unwrap());
        assert_eq!(
            s.checkpoint(id, b"ab", 1, 2, true, &mut dst).unwrap(),
            if id == 3 { -1 } else { 0 }
        );
    }
}
