// Test the adapter arithmetic without allocating multi-gigabyte buffers.
include!("capacity.in");

#[test]
fn growth_reaches_the_last_slice_element() {
    let limit = u32::MAX as usize;
    for (old, next) in [(0, 1), (1, 2), (limit / 2, limit - 1),
                        (limit / 2 + 1, limit), (limit - 1, limit)] {
        assert_eq!(larger(old), next);
    }
    assert!(std::panic::catch_unwind(|| larger(limit)).is_err());
}

#[test]
fn room_for_every_tuple_including_incomplete_arrays() {
    for i in 0..4096 {
        let min = 7 * i;
        assert!(roster_words(min) >= 3 * i);
        assert!(roster_words(min) % 3 == 0);
    }
    let limit = u32::MAX as usize;
    assert!(roster_words(limit) >= limit / 7 * 3);
    assert!(roster_words(limit) <= limit);
}
