fn check_glow() {
    check_surface();
    check_particles();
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

fn check_surface() {
    assert_eq!(k::g3_surface_pattern(11).unwrap().tag, 11);
    assert_eq!(k::g3_surface_effect(3).unwrap().tag, 3);
    let mut names = [0; 48];
    assert_eq!(k::g3_effects_name(1, &mut names).unwrap(), 10);
    assert_eq!(k::g3_effects_list(1).unwrap(), d::fnv1a(b"Atmosphere"));
    let g = k::g3_grow_new(100, 11, 0, 1).unwrap();
    assert_eq!(g.start_tick, 100);
    assert_eq!(k::g3_grow_end(&g).unwrap(), 111);
    let a = k::g3_atmosphere_default().unwrap();
    assert_eq!(a.tick_hz, 60f32.to_bits());
    let mut held = [0; 35];
    assert!(k::g3_atmosphere_words(&a, &mut held).unwrap());
    assert_eq!(k::g3_effects_options(0, 2, true).unwrap(), 2);
    assert_eq!(k::g3_effects_register(7, 8, true).unwrap(), 16);
    let mut owner = [0; 1];
    assert_eq!(
        k::g3_effects_sync(false, 1, b"a", &a, &mut held, &mut owner).unwrap(),
        1
    );
    let mut bank = [0; 34];
    let mut pool = [0; 4];
    assert_eq!(k::g3_effects_space(0, 0, 1, true).unwrap().count, 2);
    assert!(k::g3_effects_models(1, 9, b"m", true, 91, false, &mut bank, &mut pool).unwrap());
    assert_eq!(k::g3_effects_until(9, &held, &bank).unwrap().completed, 91);
    assert!(k::g3_effects_note(1, 9, 1, b"x", true, &mut bank, &mut pool).unwrap());
    assert!(k::g3_effects_forget(9, &mut bank, &mut pool).unwrap());
    assert_eq!(k::g3_effects_room(1, 0, 0, 0).unwrap(), 8193);
    assert_ne!(
        k::g3_effects_text(0, 0, 0, false, b"s", b"", b"", &mut names).unwrap(),
        0
    );
}

fn check_particles() {
    let mut name = [0; 64];
    assert_eq!(k::g3_particles_list(1).unwrap(), d::fnv1a(b"Emitter3D"));
    assert_eq!(k::g3_particles_name(1, &mut name).unwrap(), 9);
    assert_eq!(k::g3_particle_shape(2).unwrap().tag, 2);
    assert_eq!(k::g3_particle_blend(1).unwrap().tag, 1);
    let v = k::g3_particle_spawn(2, 1f32.to_bits(), 0, 0).unwrap();
    assert_eq!(v.tag, 2);
    assert_eq!(k::g3_emitter_count(5001).unwrap(), 4096);
    let e = k::g3_emitter_burst(4, 19, 11).unwrap();
    assert_eq!(e.seed, 11);
    assert_eq!(k::g3_emitter_stream(8, 3).unwrap().looping, 1);
    let e = k::g3_emitter_edit(&e, 0, &[0, 1f32.to_bits()]).unwrap();
    assert_eq!(e.life_max, 1f32.to_bits());
    assert_eq!(k::g3_emitter_check(&e, v, 0, 0, 0).unwrap().completed, 81);
    let mut dst = [0; 40];
    assert!(k::g3_emitter_encode(&e, v, 0, 0, 0, &mut dst).unwrap());
    assert_eq!(dst[31], 11);
    assert_eq!(k::g3_particles_3d_new(4, 1).unwrap().session, 4);
    assert_eq!(k::g3_particles_3d_space(0, 0, 1).unwrap().first, 12);
    assert_eq!(k::g3_particles_3d_symbol(0, &mut name).unwrap(), 11);
    assert_eq!(k::g3_particles_3d_register(4).unwrap().count, 160);
    assert_eq!(k::g3_particles_3d_key(77).unwrap(), 77);
    let mut bank = [0; 12];
    let mut pool = [0; 1];
    assert_eq!(
        k::g3_particles_3d_sync(1, 9, b"x", true, &e, v, 0, 0, 0, &mut bank, &mut pool, &mut dst)
            .unwrap()
            .op,
        3
    );
    assert_eq!(k::g3_particles_3d_until(9, &bank).unwrap().completed, 81);
    assert_eq!(
        k::g3_particles_3d_draw(true, true, true, 0, &bank)
            .unwrap()
            .count,
        6
    );
    assert_eq!(
        k::g3_particles_3d_forget(9, &mut bank, &mut pool).unwrap(),
        1
    );
    let mut placed = [0; 6];
    let mut view = [0; 20];
    for i in 0..4 {
        view[i * 5] = 1f32.to_bits();
    }
    view[18] = 100;
    view[19] = 80;
    let data: Vec<_> = dst.into_iter().flat_map(u32::to_le_bytes).collect();
    assert_eq!(
        k::g3_particles_3d_report(&view, &[0; 3], &data, &mut placed).unwrap(),
        0
    );
    assert_eq!(
        placed,
        [0, 0, 100f32.to_bits(), 80f32.to_bits(), 0, u32::MAX]
    );
    assert_eq!(
        k::g3_particles_3d_report(&[], &[], &[], &mut placed).unwrap(),
        1
    );
}
