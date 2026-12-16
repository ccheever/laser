// Test-only comparison against the original writer in the control build.
// An empty patch retains the set. An empty whole frame clears it.
// The seeded bank bypasses both helpers so neither can pass by failing
// during setup. Duplicate and extreme event IDs have no matching rows.
fn check_empty_frames(
    encode: impl Fn(
        bool,
        &exact_scene::Snapshot,
        &[(u32, u8)],
        &mut Vec<u8>,
        &mut crate::ah_loan::Live,
        &mut Vec<u8>,
        &mut std::collections::BTreeSet<u32>,
    ),
) {
    let snapshot = exact_scene::Snapshot::default();
    let mut stock = std::collections::BTreeSet::from([0, 7, u32::MAX]);
    let mut live = crate::ah_loan::Live::new();
    live.replace(stock.clone());
    let mut expected = vec![37];
    let mut actual = expected.clone();
    let events = [(u32::MAX, 2), (5, 255), (0, 0), (5, 0)];
    for whole in [false, true] {
        encode(
            whole,
            &snapshot,
            &events,
            &mut actual,
            &mut live,
            &mut expected,
            &mut stock,
        );
        assert_eq!(expected, [37]);
        assert_eq!(actual, expected);
        assert_eq!(stock.is_empty(), whole);
        assert_eq!(live.snapshot(), stock);
    }
}

#[test]
fn ah_vectors_membership() {
    check_empty_frames(|whole, snapshot, events, buf, live, expected, stock| {
        crate::vectors::stock_encode(expected, whole, None, snapshot, events, true, false, stock);
        crate::vectors::encode_vector_tail(buf, whole, None, snapshot, events, true, false, live);
    });
}

#[test]
fn ah_transforms_membership() {
    check_empty_frames(|whole, snapshot, events, buf, live, expected, stock| {
        crate::transforms::stock_encode(expected, whole, None, snapshot, events, stock);
        crate::transforms::encode_transform_tail(buf, whole, None, snapshot, events, live);
    });
}

#[test]
fn ah_video_membership() {
    check_empty_frames(|whole, snapshot, events, buf, live, expected, stock| {
        crate::video::stock_encode(expected, whole, None, snapshot, events, stock);
        crate::video::encode_video_tail(buf, whole, None, snapshot, events, live);
    });
}
