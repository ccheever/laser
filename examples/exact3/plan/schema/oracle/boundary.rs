use schema_rows::{call, indices, positions, span, wire};

#[test]
fn exact_fit_and_empty_end() {
    assert_eq!(indices(1, 2, 3), 1..3);
    assert_eq!(span(u32::MAX, 0, u32::MAX as usize), u32::MAX..u32::MAX);
    assert_eq!(positions(3).collect::<Vec<_>>(), vec![0, 1, 2]);
    assert_eq!(wire(3, 3), None);
}
#[test]
#[should_panic]
fn past_pool() {
    indices(1, 3, 3);
}
#[test]
#[should_panic]
fn overflowing_span() {
    span(u32::MAX, 1, u32::MAX as usize);
}
#[test]
#[should_panic]
fn overflowing_argument_count() {
    call(3, 1, usize::MAX, false, 2);
}
#[test]
#[should_panic]
fn overflowing_row_count() {
    let _ = positions(usize::MAX);
}
