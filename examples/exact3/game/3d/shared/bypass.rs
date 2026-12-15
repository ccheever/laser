fn check_shared() {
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
