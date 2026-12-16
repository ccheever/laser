// Regression inputs from the independent audit. Run on both implementations.
use exact_num::{Exponent, Fixed, Shortest, Shortest32};

#[test]
fn precision() {
    assert_eq!(format!("{:.2?}", Shortest(1.0)), "Shortest(1.00)");
}
#[test]
fn sign() {
    assert_eq!(format!("{:+?}", Shortest(1.0)), "Shortest(+1.0)");
}
#[test]
fn field_width() {
    assert_eq!(
        format!("{:10?}", Fixed(1.0, 3)),
        "Fixed(       1.0,          3)"
    );
}
#[test]
fn hex_count() {
    assert_eq!(format!("{:x?}", Fixed(1.0, 10)), "Fixed(1.0, a)");
}
#[test]
fn zero_pad() {
    assert_eq!(format!("{:08.3?}", Exponent(-2.5)), "Exponent(-002.500)");
}
#[test]
fn round_even() {
    assert_eq!(format!("{:.1?}", Shortest32(0.25)), "Shortest32(0.2)");
}
#[test]
fn wide_count() {
    assert_eq!(
        format!("{:?}", Fixed(0.1, usize::MAX)),
        format!("Fixed(0.1, {})", usize::MAX)
    );
}
