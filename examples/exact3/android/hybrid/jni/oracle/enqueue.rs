#[cfg(test)]
pub(crate) fn ah_enqueue(s: &mut HybridGestureSession) -> [String; 3] {
    let commit = GestureCommit {
        node: u64::MAX,
        kind: exact_motion::gesture::GestureCommitKind::DoubleTap,
    };
    let want = [
        commit.node.to_string(),
        commit.wire_id().to_string(),
        commit.format_payload(),
    ];
    let cue = |kind| GestureProgramEvent::Haptic(HapticCue { node: 1, kind });
    s.record_events(vec![
        cue(HapticKind::ImpactMedium),
        GestureProgramEvent::Commit(commit),
        cue(HapticKind::Selection),
    ]);
    want
}
