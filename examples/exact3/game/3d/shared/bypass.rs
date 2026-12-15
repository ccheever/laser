fn check_shared() {
    let mut book = k::G3MotionBook::default();
    assert!(k::g3_motion_retained(&mut book, 15, 4, 1).unwrap());
    assert_eq!([book.hosts, book.moving], [15, 4]);
    assert!(k::g3_motion_note(&mut book, 4, 5, 3).unwrap());
    assert!(k::g3_motion_note(&mut book, 6, 2, 1).is_err());
    assert_eq!([book.counts.socket_pending, book.counts.socket_composed], [1, 3]);
    assert!(k::g3_motion_clear(&mut book, false).unwrap());
    assert_eq!(book.counts, k::G3AnimationWork::default());
    assert_eq!([book.hosts, book.moving], [15, 4]);
    let mut work = k::g3_model_work_new().unwrap();
    let mut delta = k::g3_model_work_new().unwrap();
    assert_eq!([work.batches, work.visits], [0, 0]);
    assert!(k::g3_model_work_note(&mut delta, 0, 3).unwrap());
    assert!(k::g3_model_work_note(&mut delta, 1, 8).unwrap());
    assert!(k::g3_model_work_note(&mut delta, 2, 1).is_err());
    assert_eq!([delta.batches, delta.visits], [3, 8]);
    assert!(k::g3_model_work_publish(&mut work, delta, true).unwrap());
    assert_eq!([work.batches, work.visits], [3, 8]);
}
