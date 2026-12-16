// A correct value alone cannot distinguish Rust substitution from a K
// result. Challenge the *successful* return in the scratch binding.
// All three variants are compiled together for each adapter call.
use std::cell::Cell;
thread_local! {
    static TARGET:Cell<Option<u32>>=const {Cell::new(None)};
    static RETURNED:Cell<Option<u32>>=const {Cell::new(None)};
}

pub fn returned(op: u32) -> bool {
    RETURNED.with(|s| s.set(Some(op)));
    TARGET.with(|s| s.get() == Some(op))
}

fn variant<const FAULT: u8, T: PartialEq + Clone>(
    op: u32,
    expected: &T,
    call: &impl Fn() -> T,
    challenge: bool,
) -> bool {
    TARGET.with(|s| s.set(challenge.then_some(op)));
    RETURNED.with(|s| s.set(None));
    let got = if FAULT == 1 {
        expected.clone()
    } else {
        let value = call();
        if FAULT == 2 {
            expected.clone()
        } else {
            value
        }
    };
    TARGET.with(|s| s.set(None));
    RETURNED.with(|s| s.get() == Some(op)) && (got == *expected) != challenge
}

pub fn check<T: PartialEq + Clone>(op: u32, expected: &T, call: impl Fn() -> T) {
    assert!(
        variant::<0, T>(op, expected, &call, false),
        "wrong or missing K result {op}"
    );
    assert!(
        variant::<0, T>(op, expected, &call, true),
        "discarded K result {op}"
    );
    assert!(
        !variant::<1, T>(op, expected, &call, false),
        "unobserved bypass {op}"
    );
    assert!(
        !variant::<2, T>(op, expected, &call, true),
        "accepted Rust after K {op}"
    );
}
