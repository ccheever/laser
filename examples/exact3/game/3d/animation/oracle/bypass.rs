fn check_animation() {
    let a = k::g3_clock_pair_new(21, 8).unwrap();
    assert_eq!(a.current, 21);
    let b = k::g3_clock_pair_set(&a, 32, 9, false).unwrap();
    assert_eq!(b.previous, 21);
    assert_eq!(k::g3_clock_pair_flags(&b, false, false, 10).unwrap(), 7);
    assert_eq!(k::g3_clock_pair_at(&b, 0).unwrap().completed, 21);
    assert_eq!(k::g3_clock_pair_key(2, 123).unwrap(), 123);
    assert_eq!(k::g3_clock_pair_turn(&b, 10).unwrap().previous, 32);
    let mut dst = [0; 48];
    assert_eq!(
        k::g3_palette_encode(&[0x33221100; 12], &mut dst).unwrap(),
        48
    );
    assert_eq!(dst[..4], [0, 17, 34, 51]);
}
