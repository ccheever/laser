fn check_animation() {
    assert_ne!(k::g3_animation_list(0).unwrap(),0);
    assert_eq!(k::g3_animation_name(1,&mut [0;32]).unwrap(),7);
    check_animation_upload();
    check_animation_rig();
    check_animation_owners();
    assert_eq!(
        k::g3_animation_bake(&[], 0, 0, 0, 0, 0).unwrap().status,
        820
    );
    assert_eq!(k::g3_animation_setup(true, true, false).unwrap(), 1);
    assert_eq!(k::g3_animation_notify(&[4, 14], 14, 0).unwrap(), 1);
    assert_eq!(
        k::g3_animation_work(3, 2, 1, 1, false, false, false)
            .unwrap()
            .completed,
        4
    );
    assert_eq!(k::g3_animation_index(&[2, 4, 5], 4).unwrap(), 1);
    assert_eq!(
        k::g3_animation_invalidate(3, true, false, true)
            .unwrap()
            .detail,
        5
    );
    assert_eq!(
        k::g3_animation_refusal(1, 1, false, false, 0, 2, 3).unwrap(),
        3
    );
    assert_eq!(k::g3_animation_node(7, 8, true).unwrap(), 7);
    assert_eq!(
        k::g3_animation_cpu(3, 1, 9, 23, true).unwrap().completed,
        32
    );
    assert_eq!(k::g3_palette_stage_size(2).unwrap().completed, 200704);
    assert_eq!(
        k::g3_palette_work(
            &[],
            0,
            0,
            &mut [],
            &mut [],
            &mut [],
            &mut [],
            &mut [],
            &mut []
        )
        .unwrap()
        .status,
        2
    );
    let mut name = [0; 17];
    assert_eq!(
        k::g3_animation_fragment(b"ok", true, &mut name).unwrap(),
        17
    );
    assert_eq!(&name, b"animated_front_ok");
    assert_eq!(
        k::g3_animation_shader(b"", b"", &mut [], &mut [], &mut []).unwrap(),
        u32::MAX
    );
    assert_eq!(
        k::g3_animation_report(&[], &[], 0, &[], &[], &[], &mut []).unwrap(),
        2
    );
    let mut spans = [0; 15];
    assert_eq!(k::g3_animation_open(&[], 0, &mut spans).unwrap(), 820);
    assert_eq!(
        k::g3_animation_pose(&[], &spans, &[], &mut [], &mut [], &mut [], &mut []).unwrap(),
        827
    );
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

fn check_animation_upload() {
    assert_eq!(
        k::g3_animation_build(9, 1, 3, 2, false).unwrap().completed,
        960
    );
    let mut dirty = [0; 2];
    assert_eq!(
        k::g3_animation_mark(3, 0, false, true, &mut dirty)
            .unwrap()
            .detail,
        1
    );
    assert_eq!(dirty[0], 3);
    assert_eq!(k::g3_animation_frame(true, 1, 1).unwrap().detail, 3);
    assert!(k::g3_animation_visible(true, true, 7, 7).unwrap());
    assert!(k::g3_animation_write(false, true, 1, 2, 3, 3).unwrap());
    let mut bytes = [0; 96];
    let q = k::g3_palette_stage(1, 1, 1, &[0], &[0x01020304; 12], &mut bytes).unwrap();
    assert_eq!(q.remaining, 96);
    assert_eq!(bytes[48], 4);
    assert_eq!(k::g3_palette_run(true, 1, 4, 4, 12).unwrap().detail, 2);
    assert_eq!(k::g3_palette_write(false, 48, 144).unwrap().bytes, 96);
}

fn check_animation_rig() {
    assert_eq!(
        k::g3_animation_pair(&[], &[], true, true, &[], &mut []).unwrap(),
        1
    );
    assert!(k::g3_animation_playing(true, true, 0, 3).unwrap());
    let q = k::g3_animation_evaluate(true, 0, 1212, 2, 0, 0, 7, false, 1, 0).unwrap();
    assert_eq!((q.detail, q.remaining), (2, 1212));
    assert_eq!(
        k::g3_animation_bind(&[], &[], 0, 0, &mut [], &mut [])
            .unwrap()
            .status,
        1
    );
    assert_eq!(
        k::g3_animation_material(&[], &[], &[], 0, 0, &mut []).unwrap(),
        1
    );
}

fn check_animation_owners() {
    let row = [0, 0, 1, 42, 3];
    assert_eq!(
        k::g3_animation_seek(0, 3, &row, b"a", &row, b"a")
            .unwrap()
            .detail,
        2
    );
    assert_eq!(
        k::g3_animation_slot(0, 7, u32::MAX, 1, 2, 0, &mut [0])
            .unwrap()
            .detail,
        1
    );
    let q = k::g3_animation_sync(
        u32::MAX,
        1,
        true,
        false,
        false,
        0,
        true,
        false,
        false,
        true,
        false,
    )
    .unwrap();
    assert_eq!(q.detail, 72);
    assert!(k::g3_animation_changed(false, 0, 0, true, 0, 0, 0, 0).unwrap());
    assert_eq!(k::g3_animation_playback(false, true).unwrap(), 1);
    let mut active = [0u64; 2];
    let mut counts = [0u64; 4];
    assert_eq!(
        k::g3_animation_active(7, 33, true, 0, 0, &mut active, &mut counts)
            .unwrap()
            .detail,
        1
    );
    assert!(k::g3_animation_until(32, false, &counts[..2]).unwrap());
    assert_eq!(k::g3_animation_wait(3, 0, 0, false, true, true).unwrap(), 4);
    assert_eq!(
        k::g3_animation_registration(3, 1, 2, 10).unwrap().completed,
        384
    );
    assert_eq!(
        k::g3_animation_pipeline(b"model_vertex", true, true).unwrap(),
        3
    );
    assert_eq!(k::g3_animation_locate(4, &[1, 4, 5]).unwrap(), 1);
}
