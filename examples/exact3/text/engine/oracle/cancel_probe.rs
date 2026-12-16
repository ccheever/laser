// The adapter drops these jobs without panicking, even on a failed call.
// Assert the state changes outside Drop, including single-use cancellation.
#[test]
fn te_itemize_cancel() {
    let mut job = engine_k::TeItemizeJob {
        stage: 1,
        written: 3,
        ..Default::default()
    };
    let result = engine_k::te_itemize_cancel(&mut job);
    assert_eq!((job.stage, job.written), (10, 0));
    assert_eq!(result, Ok(true));
    let cancelled = job;
    assert_eq!(engine_k::te_itemize_cancel(&mut job), Ok(false));
    assert_eq!(job, cancelled);
}

#[test]
fn te_itemize_cancel_shape() {
    let mut job = engine_k::TeItemizeShape {
        stage: 1,
        written: 3,
        projected: 2,
        received: 1,
        ..Default::default()
    };
    let result = engine_k::te_itemize_cancel_shape(&mut job);
    assert_eq!((job.stage, job.written, job.projected, job.received), (8, 0, 0, 0));
    assert_eq!(result, Ok(true));
    let cancelled = job;
    assert_eq!(engine_k::te_itemize_cancel_shape(&mut job), Ok(false));
    assert_eq!(job, cancelled);
}
