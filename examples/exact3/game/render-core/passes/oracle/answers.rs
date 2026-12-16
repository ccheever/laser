// Direct ABI checks use a successful return with a changed payload.
// The caller must observe it even if the unmodified answer is available.
mod k {
    include!(concat!(env!("OUT_DIR"), "/answers-binding.rs"));
}
fn main() {
    let target = std::env::var("RC_SENTINEL").unwrap_or_default();
    let replace = std::env::var_os("RC_ORIGINAL").is_some();
    let mut seen = false;
    macro_rules! check {
        ($name:ident($($arg:expr),*), $answer:expr) => {{
            let answer = $answer;
            let native = k::$name($($arg),*).unwrap();
            let active = target == stringify!($name);
            let returned = if active && replace { answer } else { native };
            if active {
                seen = true;
                assert_ne!(returned, answer, "lost native result {}", target);
            } else {
                assert_eq!(returned, answer, "{}", stringify!($name));
            }
        }}
    }
    let header = k::RcRegistrationState {
        renderer: 7,
        owner: 0,
        flags: 0,
    };
    check!(rc_phase_fit(&[header], 7, 0), true);
    check!(
        rc_phase_partition(header, 7, 0, &[Default::default()], &mut [0]),
        1
    );
    let mut batch = k::RcBatch {
        pipeline: 4,
        geometry: 7,
        keys_end: u64::MAX,
        ..Default::default()
    };
    let id = k::RcGeometryId {
        index: 1,
        owner: 0,
        renderer: 7,
    };
    check!(rc_batch_admit(header, id, 2, 3, 2, false), 0);
    check!(rc_batch_formats(1, 1, &[1, 2], &[1, 3]), 2);
    check!(rc_batch_bounds(&batch, 8), 8);
    let reach = k::RcReach {
        first: 1,
        count: 2,
        low: 1,
        high: 3,
    };
    check!(rc_batch_validate(reach, 3, u32::MAX, 3), true);
    check!(rc_batch_new(4, 7), batch);
    check!(rc_batch_equal(&batch, &batch, 1, 1, 2, 2), true);
    check!(rc_batch_edit(&mut batch, 2, 0, 0, -1), true);
    check!(rc_batch_source(false, 1, 2, true, true, 1, 1), 1);
    check!(rc_batch_shape(true, false), 2);
    check!(rc_batch_extent(2, 1, 3), 2);
    check!(rc_batch_reach(true, 0, 3, 0, 4), true);
    check!(rc_batch_draws(true, true, &[2, 7]), 5);
    check!(rc_pass_reads(b"post", b"post"), true);
    check!(
        rc_pass_draw(
            &mut Default::default(),
            &mut [Default::default()],
            0,
            &Default::default(),
            0,
            0
        ),
        true
    );
    check!(rc_lit(&mut [1, 0], 2, 0, true, false, false), 1);
    let message = "view 64 is asked lit, and a renderer lights the views 0 to 63; fix: give the lit view an id under 64";
    check!(
        rc_lit_message(64 << 32 | 177, &mut [0; 256]),
        message.len() as u32
    );
    check!(rc_blend_holds(true, false, false, false, true), true);
    check!(rc_blend_order(&[2, 1], &mut [0; 2], &mut [0; 2]), true);
    check!(
        rc_blended_depth(&[0; 16], &[0; 6], 0),
        (!f32::MIN.to_bits()) as u64
    );
    check!(rc_merge_depth(1, 1, 1, false), 3);
    check!(rc_phases_plan(1, 1, 3, &[], false, &mut [0; 68]), 1);
    let row = k::RcDeferredKey {
        revision: 9,
        ..Default::default()
    };
    check!(rc_order_keep(&mut [1], &[row]), true);
    check!(rc_order_wrap(&mut [9], &[8], false, false, false), true);
    check!(rc_order_expired(&[9], &[8], &[row]), true);
    check!(
        rc_order_matches(
            &[0; 16],
            &[0; 16],
            &Default::default(),
            0,
            0,
            &[row],
            &[row]
        ),
        true
    );
    check!(rc_pixel_grid(2, 2, 1, 4, true, &mut [0; 4]), 272);
    check!(rc_pixel_scene(false, true, false, false, false), true);
    check!(
        rc_pixel_raster(true, false, false, true, false, false, false, false),
        1
    );
    check!(rc_pixel_option(true, false), false);
    check!(rc_pixel_lookup(&[1 << 32], 0), 1u64 << 32);
    check!(
        rc_pixel_prepare(&mut [], &mut [], 0, 0, &Default::default(), false, 0, 0),
        6
    );
    check!(
        rc_pixel_resize(&[], &[], 0, &mut [0; 4], &mut [Default::default(); 4]),
        true
    );
    check!(rc_pixel_bars(true, true, true, false, 0, &mut [0; 4]), 2);
    check!(rc_pixel_clear(&[0; 4], &mut [0; 16]), true);
    check!(rc_post_variant(3, 4, true, false, true), 4);
    check!(rc_post_inspect(false, true, false), true);
    check!(rc_post_present(false, true, true, false), true);
    check!(rc_post_retire(false, false, true, true, false, false), true);
    check!(rc_post_sweep(true, true, false, false), true);
    let hooks = k::RcPassHooks { post: 1, layers: 0 };
    check!(rc_post_bind(&[header], 7, 0, false, false), hooks);
    check!(rc_post_pick(&[(3u64 << 32) | 4], 3, false, true), 4);
    check!(rc_post_finish(12), true);
    check!(rc_post_phase(0x3f800000), true);
    check!(
        rc_post_intern(
            &mut [k::RcPassTarget {
                tag: 1,
                ..Default::default()
            }],
            &[2],
            b"id"
        ),
        true
    );
    check!(rc_post_schedule(hooks, &[], &[], 0, 0, &[]), 8);
    let key = k::RcClearKey {
        format: 1,
        samples: 4,
        depth: 1,
    };
    let req = k::RcClearRequest {
        index: 0,
        create: 1,
        buffers: 3,
    };
    check!(rc_clear_request(&[], key, 3, 1), req);
    check!(
        rc_clear_commit(&mut [Default::default()], key, req, 0),
        true
    );
    check!(rc_pixel_uniform(true, true, true), 7);
    check!(rc_pixel_epoch(u64::MAX, true, false), 0);
    check!(
        rc_pixel_fill(&mut Default::default(), 1, 2, b"AB", &mut [0; 2]),
        0
    );
    assert!(target.is_empty() || seen);
}
