mod limits;
use limits::{append_size, next_capacity, words};

#[test]
fn last_representable_offset() {
    let last = usize::try_from(u32::MAX).unwrap();
    assert_eq!(append_size(last - 4, 4), u32::MAX);
    assert!(std::panic::catch_unwind(|| append_size(last, 1)).is_err());
}

#[test]
#[should_panic(expected = "background length overflow")]
fn overflow_before_conversion() {
    append_size(usize::MAX, 1);
}

#[test]
fn refusal_words_are_reserved() {
    let limit = usize::try_from(u32::MAX - 2).unwrap();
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
