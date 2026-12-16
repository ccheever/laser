// Negative controls at entries without a positive witness in the four suites.
mod k {
    include!(concat!(env!("OUT_DIR"), "/witness.rs"));
}

fn main() {
    let header = k::RcRegistrationState {
        renderer: 7,
        owner: 0,
        flags: 0,
    };
    assert!(k::rc_phase_fit(&[header], 7, 0).unwrap());
    let mut ids = [0; 2];
    let b = k::RcCheckedBatch {
        deferred: 1,
        ..Default::default()
    };
    assert_eq!(
        k::rc_phase_partition(header, 7, 0, &[b, Default::default()], &mut ids).unwrap(),
        1
    );
    assert_eq!(ids, [1, 0]);
    assert_eq!(
        k::rc_batch_source(false, 1, 2, true, true, 1, 1).unwrap(),
        1
    );
    assert_eq!(k::rc_batch_shape(true, false).unwrap(), 2);
    assert!(k::rc_batch_reach(true, 0, 3, 0, 4).unwrap());
    let a = k::rc_batch_new(7, 9).unwrap();
    assert!(k::rc_batch_equal(&a, &a, 3, 3, 1, 1).unwrap());
    assert!(!k::rc_batch_equal(&a, &a, 3, 3, 1, 2).unwrap());
    assert_eq!(k::rc_batch_draws(true, true, &[0, 3, 8, 11]).unwrap(), 6);
    assert!(k::rc_blend_holds(true, false, false, false, true).unwrap());
    assert!(!k::rc_blend_holds(true, true, true, false, true).unwrap());
    let row = k::RcDeferredKey {
        revision: 9,
        ..Default::default()
    };
    let mut high = [1];
    assert!(k::rc_order_keep(&mut high, &[row]).unwrap());
    assert_eq!(high, [9]);
    assert!(k::rc_order_expired(&high, &[8], &[row]).unwrap());
    assert!(k::rc_order_wrap(&mut high, &[8], true, false, false).unwrap());
    assert_eq!(high, [8]);
    assert!(k::rc_order_matches(
        &[0; 16],
        &[0; 16],
        &Default::default(),
        1,
        0,
        &[row],
        &[row]
    )
    .unwrap());
    let key = k::RcClearKey {
        format: 1,
        samples: 4,
        depth: 1,
    };
    let mut writer = k::RcWriter::default();
    let mut bytes = [0; 4];
    assert_eq!(
        k::rc_pixel_fill(&mut writer, 1, 2, b"abcd", &mut bytes).unwrap(),
        0
    );
    assert_eq!(
        (writer.count, writer.length, writer.written, bytes),
        (1, 4, 4, *b"abcd")
    );
    let req = k::rc_clear_request(&[], key, 3, 1).unwrap();
    assert_eq!((req.index, req.create, req.buffers), (0, 1, 3));
    assert!(k::rc_clear_commit(&mut [Default::default()], key, req, 0).unwrap());
    assert_eq!(k::rc_pixel_uniform(true, true, true).unwrap(), 7);
    assert_eq!(k::rc_pixel_epoch(u64::MAX, true, false).unwrap(), 0);
    let mut message = [0; 256];
    let n = k::rc_lit_message((64 << 32) | 177, &mut message).unwrap();
    assert!(message[..n as usize].starts_with(b"view 64 is asked lit"));
    assert_eq!(k::rc_post_variant(3, 4, true, false, true).unwrap(), 4);
    assert_eq!(
        k::rc_post_pick(&[(3u64 << 32) | 4], 3, false, true).unwrap(),
        4
    );
    assert!(k::rc_post_retire(false, false, true, true, false, false).unwrap());
    assert!(k::rc_post_phase(0x3f800000).unwrap());
    assert!(k::rc_post_present(false, true, true, false).unwrap());
    assert!(!k::rc_post_present(true, true, true, true).unwrap());
}
