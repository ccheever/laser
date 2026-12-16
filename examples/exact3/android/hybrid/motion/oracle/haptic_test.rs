#[test]
fn ah_cue_detach_order() {
    let mut s = HybridGestureSession::new(1.0);
    let commit = GestureCommit {
        node: 7,
        kind: exact_motion::gesture::GestureCommitKind::DoubleTap,
    };
    let cue = |node, kind| GestureProgramEvent::Haptic(HapticCue { node, kind });
    s.record_events(vec![
        cue(2, HapticKind::Commit),
        cue(1, HapticKind::ImpactMedium),
        GestureProgramEvent::Commit(commit.clone()),
        cue(2, HapticKind::ImpactLight),
        cue(8, HapticKind::Selection),
        cue(1, HapticKind::ImpactLight),
        cue(1, HapticKind::Commit),
    ]);
    s.detach_node(2);
    assert_eq!(s.take_haptics(), [2, 0, 1, 3]);
    assert!(s.take_haptics().is_empty());
    assert_eq!(s.take_commits(), [commit]);
}
