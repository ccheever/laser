#![allow(dead_code)]
use exact_game_core::{components, Look, Tick};
use std::any::Any;
use std::panic::{catch_unwind, AssertUnwindSafe};
include!("original.rs");

#[derive(Clone, Copy, PartialEq)]
struct A(u64);
#[derive(Clone, Copy, PartialEq)]
struct B(u64);
components! { looks: [A, B] }

fn make(tag: usize, n: u64) -> Erased {
    match tag {
        0 => Box::new(Buffer::<A>(None)),
        1 => boxed(A(n)),
        _ => boxed(B(n)),
    }
}
fn check<T: Look>(a: &Erased, b: &Erased, visible: bool, word: fn(&T) -> u64) -> [u64; 4] {
    catch_unwind(AssertUnwindSafe(|| {
        let pair = (a.as_any(), visible.then(|| b.as_any()));
        match typed::<T>(pair) {
            None => [0; 4],
            Some((v, prior)) => [1, word(v), u64::from(prior.is_some()), prior.map_or(0, word)],
        }
    })).unwrap_or_else(|panic| {
        let text = panic.downcast_ref::<String>().map(String::as_str)
            .or_else(|| panic.downcast_ref::<&str>().copied());
        assert_eq!(text, Some("a committed look holds its value"));
        [2, 0, 0, 0]
    })
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for cur in 0..3 {
        for old in 0..3 {
            for visible in [false, true] {
                let a = make(cur, u64::MAX);
                let b = make(old, 19);
                for result in [check::<A>(&a, &b, visible, |v| v.0),
                               check::<B>(&a, &b, visible, |v| v.0)] {
                    for word in result { println!("{word}"); }
                }
            }
        }
    }
}
