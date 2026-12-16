#[test]
fn ah_motion_projection() {
    let mut session = HybridGestureSession::new(0.0);
    assert!(matches!(
        HybridGestureSession::scroll_axes(2),
        ScrollAxes::Vertical
    ));
    assert!(matches!(
        HybridGestureSession::scroll_axes(20),
        ScrollAxes::None
    ));
    assert_eq!(session.pointer_result(None), 0);
    assert_eq!(session.reorder_slop(), PlatformFeel::android().slop);
    assert_eq!(HybridGestureSession::lift_ids(4, 5, None, 7), [4, 5, 0, 7]);
    assert_eq!(
        HybridGestureSession::lift_ids(0, 5, Some(u64::MAX), 7),
        [0, 5, -1, 7]
    );
    assert_eq!(session.next_deadline(), -1.0);
    assert_eq!(session.reorder_sibling_offsets(1.0), vec![0.0]);
    assert_eq!(
        HybridGestureSession::hint_values(4294967297, 2, -11.0),
        [4294967297.0, 2.0, -11.0]
    );
    assert!(matches!(
        HybridGestureSession::reorder_command(2, 57),
        Some(ReorderStepAction::MoveToList(57))
    ));
    assert!(HybridGestureSession::reorder_command(u32::MAX, 1).is_none());
}
