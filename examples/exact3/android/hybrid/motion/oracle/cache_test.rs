#[test]
fn ah_cached_styles_retire_with_gesture_rows() {
    let mut live = std::collections::BTreeSet::new();
    let mut cache = Default::default();
    let mut out = Vec::new();
    let snapshot = crate::Snapshot::default();
    encode_gesture_tail(
        &mut out,
        false,
        &[],
        &[],
        &[],
        &mut live,
        &mut cache,
        &snapshot,
    );
    let first = (31, [u32::MAX, 1, 2, 3, 4, 0x80000000]);
    cache.insert(55, first);
    cache.insert(17, (1, [0; 6]));
    encode_gesture_tail(
        &mut out,
        false,
        &[17],
        &[],
        &[],
        &mut live,
        &mut cache,
        &snapshot,
    );
    assert_eq!(cache.get(&55).copied(), Some(first));
    assert!(cache.get(&17).is_none());
    encode_gesture_tail(
        &mut out,
        true,
        &[],
        &[],
        &[],
        &mut live,
        &mut cache,
        &snapshot,
    );
    assert!(cache.get(&55).is_none());
}
