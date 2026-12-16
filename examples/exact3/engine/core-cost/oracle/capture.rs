// Separate from the pinned suite. Exercise the real driver and flush
// with capture disabled, enabled and reset on the calling thread.
use exact_core_cost::{
    calibrate, decode,
    drive::{rows_op, Op},
    product::rows,
};

#[test]
fn dirty_root_capture() {
    let plan = decode(rows::BYTES);
    let read = || {
        rows_op(
            rows::core_with_layout(&plan, calibrate::rows_layout::<true>),
            10,
            Op::One(0),
            |_| {},
        )
    };
    let before = read();
    let (during, charge) = calibrate::capture_layout(read);
    assert_eq!(before.texts, during.texts);
    assert_eq!(before.url, during.url);
    assert!(!during.phases.is_empty());
    assert_eq!(calibrate::stop_layout_capture(), charge);
    #[cfg(not(target_os = "macos"))]
    assert_eq!(charge, 0);
    calibrate::start_layout_capture();
    assert_eq!(calibrate::stop_layout_capture(), 0);
}
