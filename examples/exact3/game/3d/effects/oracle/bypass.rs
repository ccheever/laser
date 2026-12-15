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
    let mut bank = [0; 17];
    let mut keys = [0; 1];
    let mut payload = [0; 96];
    let space = k::g3_glow_space(0, 0, 1).unwrap();
    assert_eq!(space.first, 17);
    assert_eq!(
        k::g3_glow_set(0, 1, true, b"a", &tracks[11..], &mut bank, &mut keys)
            .unwrap()
            .op,
        2
    );
    let pos = k::g3_glow_find(&bank, &keys, b"a").unwrap();
    assert_eq!(pos, 0x80000000);
    assert!(k::g3_glow_has(pos, &bank).unwrap());
    assert!(k::g3_glow_write(pos, &bank, &mut payload).unwrap());
    assert_eq!(word(&payload, 48), tracks[11]);
    assert_eq!(k::g3_glow_list(1).unwrap(), d::fnv1a(b"Glow"));
    assert_eq!(k::g3_glow_name(1, &mut payload).unwrap(), 4);
    assert_eq!(k::g3_glow_until(1, 2, 1).unwrap().completed, 4);
    assert_eq!(k::g3_glow_register(2).unwrap(), 11);
    let source = b"var c = m[1].rgb;";
    let n = k::g3_glow_capacity(source.len() as u32).unwrap();
    assert!(n > source.len() as u32);
    let mut out = vec![0; n as usize];
    assert_eq!(k::g3_glow_text(source, &mut out).unwrap(), n);
}
