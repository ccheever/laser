fn check_models() {
    check_sync();
    check_model_bundle();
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

fn check_sync() {
    let cat = include_bytes!("scene.bin");
    let mut plan = [0; 17];
    let q = k::g3_model_assets_new(cat, true, true, false, false, &mut plan).unwrap();
    assert_eq!(q.status, 0);
    let index = k::g3_model_assets_index(cat, &plan, 7, true, 0, &Default::default()).unwrap();
    assert_eq!(index.remaining, 1);
    assert!(k::g3_model_assets_ready(&index, true).unwrap());
    let q = k::g3_models_sync(1, 0, false, false, true, 2, true, false, true, false).unwrap();
    assert_eq!(q.detail, 77);
    let p = k::g3_model_part(72, 0, 6, 0, 24, 1, true, true).unwrap();
    assert_eq!(p.completed, 0x4800000600000018);
    assert_eq!(k::g3_model_drawn_slot(24, 1 << 30).unwrap(), 7);
    let mut counts = [0; 8];
    assert!(k::g3_model_drawn(24, 1 << 30, true, &mut counts).unwrap());
    assert_eq!(counts[7], 1);
    assert_eq!(
        k::g3_model_turn(p.completed, 0, true, false)
            .unwrap()
            .remaining,
        1 << 30
    );
    let mut rows = [0; 2];
    assert_eq!(
        k::g3_model_stand_count(0x8000000100000000, true, 0, &mut rows)
            .unwrap()
            .detail,
        1
    );
    let socket = include_bytes!("socket.bin");
    let mut out = [0; 16];
    assert!(k::g3_model_assets_socket(&socket[..240], b"joint", true, &mut out).unwrap());
    assert_eq!(k::g3_model_assets_work(7, 4, 5, true).unwrap().remaining, 9);
    let mut entries = [0; 2];
    assert_eq!(
        k::g3_model_assets_entries(cat, &plan, &mut entries)
            .unwrap()
            .completed,
        3
    );
    assert_eq!(k::g3_solids_anisotropy(false, 8).unwrap().detail, 8);
    assert_eq!(k::g3_solids_models(false, false, true).unwrap().detail, 1);
    let mut text = [0; 512];
    assert!(
        k::g3_model_patch_mip_bias(b"let pool = word >> 12u;\n", false, &mut text).unwrap() > 24
    );
    assert_eq!(k::g3_model_bounds(&plan, 0, 0, true).unwrap().op, 2);
    assert_eq!(
        k::g3_model_group_id(b"joint").unwrap(),
        exact_game_core::data::fnv1a(b"joint")
    );
    assert!(k::g3_model_seeded(8, 3, true).unwrap());
    assert_eq!(k::g3_model_layer(7, 10).unwrap().detail, 5);
    assert!(k::g3_model_motion(true, true).unwrap());
}

fn check_model_bundle() {
    assert!(k::g3_model_parts(256, &[0, 65532, 65533, 65534, 65535]).unwrap());
    assert_eq!(
        k::g3_model_picture_bytes(include_bytes!("pixels.bin"), true, 2)
            .unwrap()
            .remaining,
        9
    );
    assert_eq!(
        k::g3_model_bundle(&[1, 0, 0, 0, 9], 0).unwrap().remaining,
        1
    );
    let b = include_bytes!("frames.bin");
    let n = u32::from_le_bytes(b[4..8].try_into().unwrap()) as usize;
    let mut arena = [0; 512];
    let mut buf = [0; 128];
    let mut dst = [0; 256];
    let out =
        k::g3_model_frames(&b[8..8 + n], &b[12 + n..], &mut arena, &mut buf, &mut dst).unwrap();
    assert_eq!(out.detail as usize, b.len());
    assert_eq!(&dst[..b.len()], b);
}
