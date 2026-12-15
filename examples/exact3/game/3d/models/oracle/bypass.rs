fn check_models() {
    check_catalogues();
    let mut v = k::g3_model_look_of(199, 3, 8).unwrap();
    assert_eq!(v.model, 199);
    v = k::g3_model_look_material(&v, 5).unwrap();
    assert_eq!(v.material, 5);
    v = k::g3_model_look_stand_in(&v, 9).unwrap();
    assert_eq!(v.has_stand, 1);
    let over = k::g3_model_look_factor(&Default::default(), 1, 10, 11, 13, 14).unwrap();
    assert_eq!(over.base_b, 13);
    let mut fx = k::g3_model_look_default().unwrap();
    assert_eq!(fx.flags, 0);
    fx = k::g3_model_look_grow(
        &fx,
        &k::G3GrowTrack {
            start_tick: 20,
            duration_ticks: 12,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(fx.grow_start, 20);
    fx = k::g3_model_look_effect(&fx, 8, 1f32.to_bits(), 0).unwrap();
    assert_eq!(fx.opacity_u8, 255);
    assert_eq!(k::g3_model_look_query(&fx).unwrap().completed, 32);
    let mut words = [0; 32];
    assert!(k::g3_model_look_pack(&v, &over, &fx, 17, &mut words).unwrap());
    assert_eq!(words[2], 13);
    assert_eq!(words[16], 17f32.to_bits());
}

fn check_catalogues() {
    assert_eq!(k::g3_model_pool(512, 0).unwrap(), 4);
    let shape = k::g3_model_pool_shape(2, 256, 2).unwrap();
    assert_eq!(shape.first, 1024);
    let mut block = [0; 16];
    assert_eq!(k::g3_model_white(3, &mut block).unwrap(), 16);
    assert_eq!(block[0], 192);
    let mut plan = [0; 14];
    assert_eq!(
        k::g3_model_assets_new(&[], false, false, false, false, &mut plan)
            .unwrap()
            .status,
        820
    );
    assert_eq!(
        k::g3_model_setup_verdicts().unwrap(),
        exact_game_core::data::fnv1a(b"E0826E0838E0838")
    );
}
