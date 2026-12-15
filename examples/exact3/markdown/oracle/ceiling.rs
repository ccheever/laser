// The fourth review's full inputs and calls. Run one at a time.
fn text(n: usize) -> String {
    "a. ".repeat(n / 3)
}

#[test]
fn line() {
    for n in [90_000_000, 84_300_000, 84_000_000] {
        let s = text(n);
        assert!(stock::plain(&s) == port::plain(&s), "line {n}");
    }
}
#[test]
fn bracket() {
    let s = "[a\n".repeat(27_000_000);
    assert!(stock::plain(&s) == port::plain(&s));
}
#[test]
fn flat_style() {
    let s = "a.".repeat(43_000_000);
    assert_eq!(
        format!("{:?}", stock::style(&s, None)),
        format!("{:?}", port::style(&s, None))
    );
}
#[test]
fn line_sel() {
    let s = text(90_000_000);
    assert_eq!(
        format!("{:?}", stock::selection(&s, stock::Range::caret(1))),
        format!("{:?}", port::selection(&s, port::Range::caret(1)))
    );
}
#[test]
fn flat_wire() {
    let s = "a.".repeat(43_000_000);
    assert!(stock::wire::style(&s, None) == port::wire::style(&s, None));
}
#[test]
fn flat_pieces() {
    let s = "a.".repeat(43_000_000);
    assert!(format!("{:?}", stock::pieces(&s)) == format!("{:?}", port::pieces(&s)));
}
#[test]
fn flat_edit() {
    let s = "a.".repeat(43_000_000);
    assert!(
        stock::wire::edit(&s, stock::Range::new(0, 1), "bold", "")
            == port::wire::edit(&s, port::Range::new(0, 1), "bold", "")
    );
}
