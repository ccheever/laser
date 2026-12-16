// Scratch-only controls for the adapter. A correct Rust substitute without
// a successful K call must fail the same check as an incorrect response.
use serde_json::{json, Value};
use std::cell::RefCell;

#[derive(Default)]
struct Probe {
    expected: Option<(u32, Value)>,
    observed: Option<(u32, Value)>,
}
thread_local! {
    static STATE: RefCell<Probe> = RefCell::new(Probe::default());
}

pub fn substitute(op: u32) -> Option<Value> {
    STATE.with(|state| {
        state
            .borrow()
            .expected
            .as_ref()
            .filter(|(key, _)| *key == op)
            .map(|(_, v)| v.clone())
    })
}

pub fn observe(op: u32, value: Value) {
    STATE.with(|state| state.borrow_mut().observed = Some((op, value)));
}

pub fn check(op: u32, expected: &Value, call: impl Fn() -> Value) {
    let accepted = |output: &Value| {
        STATE.with(|state| {
            let p = state.borrow();
            output == expected
                && p.observed
                    .as_ref()
                    .is_some_and(|(k, v)| *k == op && v == output)
        })
    };
    STATE.with(|state| *state.borrow_mut() = Probe::default());
    let real = call();
    assert!(accepted(&real), "missing K result for {op}");
    let wrong = if expected == &json!(false) {
        json!(true)
    } else {
        json!(false)
    };
    assert!(!accepted(&wrong), "substituted answer for {op}");
    STATE.with(|state| {
        *state.borrow_mut() = Probe {
            expected: Some((op, expected.clone())),
            observed: None,
        }
    });
    let bypass = call();
    assert_eq!(&bypass, expected);
    assert!(!accepted(&bypass), "bypassed entry {op}");
    STATE.with(|state| *state.borrow_mut() = Probe::default());
}
