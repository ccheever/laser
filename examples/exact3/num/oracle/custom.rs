// External callers of the public extension point, run against both crates.
use exact_num::{push_text, text, Piece};
use std::cell::Cell;

struct Wrap(&'static str);
struct Sep;
struct Count<'a>(&'a Cell<usize>);
struct Len;
struct Undo;
struct Clear;
struct Stop;

impl Piece for Wrap {
    fn push_to(&self, out: &mut String) {
        out.push('<');
        out.push_str(self.0);
        out.push('>');
    }
}
impl Piece for Sep {
    fn push_to(&self, out: &mut String) {
        if !out.is_empty() && !out.ends_with(", ") {
            out.push_str(", ");
        }
    }
}
impl Piece for Count<'_> {
    fn push_to(&self, _: &mut String) {
        self.0.set(self.0.get() + 1);
    }
}
impl Piece for Len {
    fn push_to(&self, out: &mut String) {
        out.push_str(&out.len().to_string());
    }
}
impl Piece for Undo {
    fn push_to(&self, out: &mut String) {
        out.pop();
    }
}
impl Piece for Clear {
    fn push_to(&self, out: &mut String) {
        out.clear();
    }
}
impl Piece for Stop {
    fn push_to(&self, out: &mut String) {
        out.push('!');
        panic!("stop");
    }
}

#[test]
fn append() {
    assert_eq!(text!("[{}|{}]", Wrap("é"), 7u8), "[<é>|7]");
}
#[test]
fn destination() {
    let mut out = String::from("a");
    push_text!(&mut out, "{}b{}", Sep, Sep);
    assert_eq!(out, "a, b, ");
}
#[test]
fn unused() {
    let calls = Cell::new(0);
    assert_eq!(text!("x", Count(&calls)), "x");
    assert_eq!(calls.get(), 0);
}
#[test]
fn length() {
    assert_eq!(text!("abc{}", Len), "abc3");
}
#[test]
fn undo() {
    assert_eq!(text!("ab{}c", Undo), "ac");
}
#[test]
fn clear() {
    assert_eq!(text!("{}{}", "xy", Clear), "");
}
#[test]
fn panic_prefix() {
    let mut out = String::from("a");
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        push_text!(&mut out, "{{{}}}{}tail", 7u8, Stop);
    }));
    assert!(r.is_err());
    assert_eq!(out, "a{7}!");
}

#[test]
fn escaped_push_boundaries_and_retry() {
    struct Capacity;
    impl Piece for Capacity {
        fn push_to(&self, out: &mut String) {
            let mut expected = String::new();
            for _ in 0..9 {
                expected.push_str("{");
            }
            assert_eq!(*out, expected);
            assert_eq!(out.capacity(), expected.capacity());
            out.clear();
        }
    }
    let template = "{{".repeat(9) + "{}after{}";
    assert_eq!(exact_num::fill(&template, &[&Capacity]), "after");
}
