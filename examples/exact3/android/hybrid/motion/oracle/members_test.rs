#[test]
fn ah_gesture_membership_and_eviction() {
    let mut live = std::collections::BTreeSet::new();
    let mut cache = Default::default();
    let snapshot = crate::Snapshot::default();
    let mut bytes = vec![255];
    let entries = [(3, "drag".into()), (1, "press".into()), (1, "".into())];
    encode_gesture_tail(
        &mut bytes,
        true,
        &[1],
        &entries,
        &[3],
        &mut live,
        &mut cache,
        &snapshot,
    );
    assert!(live.contains(&1));
    assert!(live.contains(&3));
    assert_eq!(&bytes[1..5], &3u32.to_le_bytes());
    assert_eq!(&bytes[38..42], &1u32.to_le_bytes());
    assert_eq!(bytes.len(), 54);
    cache.insert(3, (31, [7; 6]));
    cache.insert(1, (15, [8; 6]));
    bytes.clear();
    encode_gesture_tail(
        &mut bytes,
        false,
        &[3],
        &[(1, "".into()), (1, "press".into())],
        &[],
        &mut live,
        &mut cache,
        &snapshot,
    );
    assert!(live.contains(&1));
    assert!(!live.contains(&3));
    assert!(cache.get(&1).is_none());
    assert!(cache.get(&3).is_none());
    assert_eq!(bytes.len(), 37);
    encode_gesture_tail(
        &mut bytes,
        true,
        &[],
        &[],
        &[],
        &mut live,
        &mut cache,
        &snapshot,
    );
    assert!(!live.contains(&1));
}
