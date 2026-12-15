// Each assertion is also run against the copy whose binding returns early.
#[test]
fn request() {
    assert_eq!(stock::plain("**yes**"), port::plain("**yes**"));
}
#[test]
fn video() {
    assert_eq!(stock::video("x.mp4"), port::video("x.mp4"));
}
#[test]
fn range() {
    assert_eq!(stock::Range::new(1, 2).end, port::Range::new(1, 2).end);
}
#[test]
fn caret() {
    assert_eq!(stock::Range::caret(3).start, port::Range::caret(3).start);
}
#[test]
fn empty() {
    assert_eq!(
        stock::Atoms::default().is_empty(),
        port::Atoms::default().is_empty()
    );
}
