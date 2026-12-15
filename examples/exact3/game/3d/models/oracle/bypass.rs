fn check_models() {
    check_catalogues();
    check_transfers();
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

fn check_transfers() {
    let cat = include_bytes!("scene.bin");
    let mesh = include_bytes!("mesh.bin");
    let pixels = include_bytes!("pixels.bin");
    let mut plan = [0; 17];
    let mut s = [0; 29];
    let mut order = [0; 2];
    let mut slots = [0; 26];
    let mut transfers = [0; 2];
    let mut rect = [0; 7];
    let mut resident = [0; 24];
    let mut spans = [0; 7];
    let q = k::g3_model_assets_new(cat, true, false, false, false, &mut plan).unwrap();
    assert_eq!(q.detail, 17);
    assert_eq!(
        k::g3_model_assets_group(cat, 31, 256, true, false, &mut s, &mut order, &mut slots)
            .unwrap()
            .completed,
        1
    );
    let mut data: &[u8] = mesh;
    for at in [0, 1] {
        let w = k::g3_model_arrival_wanted(cat, &s, &order, &slots, 0).unwrap();
        assert_eq!(w.detail, at + 1);
        let r = k::g3_model_arrival_record(
            cat,
            data,
            w.completed,
            &mut s,
            &mut order,
            &mut slots,
            &mut transfers,
        )
        .unwrap();
        assert_eq!(r.detail, 1);
        assert_eq!(transfers[0], at);
        data = pixels;
    }
    assert_eq!(
        k::g3_model_arrival_state(2, 0, false, &mut s)
            .unwrap()
            .bound,
        256
    );
    let next = k::g3_model_arrival_next(&order, &mut s, &mut slots).unwrap();
    assert_eq!(next.detail, 1);
    let open = k::g3_model_arrival_open(mesh, &plan, &mut s, &mut spans).unwrap();
    assert_eq!(open.completed, 1);
    let mut row = [0; 128];
    k::g3_model_arrival_material(cat, mesh, &spans, 0, &mut row).unwrap();
    assert_eq!(&row, include_bytes!("payload.bin"));
    let q =
        k::g3_model_arrival_step(cat, mesh, &plan, true, &mut s, &mut resident, &mut rect).unwrap();
    assert_eq!((q.detail, q.remaining), (2, 3));
    let mut words = [0; 6];
    assert!(k::g3_model_arrival_indices(mesh, 0, 3, &mut words).unwrap());
    assert_eq!(words, [0, 1, 2, 0, 2, 1]);
    assert_eq!(
        k::g3_model_arrival_finish(&plan, 62, true, &mut s)
            .unwrap()
            .status,
        4
    );
}
