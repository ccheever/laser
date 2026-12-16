mod limits;
use limits::{next_capacity, packed_size, words};

#[test]
fn last_representable_offset() {
    let last = usize::try_from(u32::MAX).unwrap();
    assert_eq!(packed_size([last - 4].into_iter()), Some(u32::MAX));
    assert_eq!(packed_size([last - 3].into_iter()), None);
    assert_eq!(packed_size([last - 8, 0].into_iter()), Some(u32::MAX));
    assert_eq!(packed_size([last - 8, 1].into_iter()), None);
    assert_eq!(packed_size([last + 1].into_iter()), None);
}

#[test]
fn wide_offsets() {
    assert_eq!(packed_size([usize::MAX].into_iter()), None);
    assert_eq!(limits::window(b"abc", usize::MAX, 2), b"");
    assert_eq!(limits::window(b"abc", 1, usize::MAX), b"bc");
}

#[test]
fn full_abi_capacity() {
    let limit = usize::try_from(u32::MAX).unwrap();
    assert_eq!(next_capacity(128), 256);
    assert_eq!(next_capacity(limit - 1), limit);
    assert!(std::panic::catch_unwind(|| next_capacity(limit)).is_err());
}

#[test]
fn both_word_boundaries() {
    let last = usize::try_from(u32::MAX).unwrap();
    assert_eq!(words(u64::from(u32::MAX)), (0, last));
    assert_eq!(words(1u64 << 32), (1, 0));
    assert_eq!(words(u64::MAX), (last, last));
}

#[test]
fn state_sized_first_loan() {
    use limits::initial_capacity;
    let limit = usize::try_from(u32::MAX).unwrap();
    assert_eq!(initial_capacity(0, 0, 0), 256);
    assert_eq!(initial_capacity(67533, 128, 80), 67997);
    assert_eq!(initial_capacity(limit - 257, 0, 0), limit - 1);
    assert_eq!(initial_capacity(limit - 256, 0, 0), limit);
    assert_eq!(initial_capacity(usize::MAX, 1, 0), limit);
}
