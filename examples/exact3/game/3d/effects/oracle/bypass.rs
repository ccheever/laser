fn check_glow() {
    let mut tracks = [0; 22];
    tracks[11] = 0.75f32.to_bits();
    let glow = k::g3_glow_new(1).unwrap();
    assert_eq!(glow.track, 1);
    assert!(k::g3_glow_check(glow, &tracks).unwrap());
    let mut slots = [0; 12];
    assert!(k::g3_glow_words(glow, &tracks, &mut slots).unwrap());
    assert_eq!(slots[0], tracks[11]);
    let mut rgb = [0; 3];
    assert!(k::g3_glow_drawn(&slots, 0, 0, &mut rgb).unwrap());
}
