//! Compile this driver against each cfg-specific Rust or adapter library.
use exact_game_core::data::refusal::{Argument, Refusal};
use exact_game_core::{Player, Tick};
use exact_game_input::*;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn check(run: impl FnOnce(), code: &str, args: Vec<Argument>) {
    let panic = catch_unwind(AssertUnwindSafe(run)).unwrap_err();
    let refusal = panic.downcast_ref::<Refusal>().unwrap();
    assert_eq!(refusal.code, code);
    if cfg!(exact_input_seed_refusal) {
        assert!(refusal.arguments.is_empty());
    } else {
        assert_eq!(refusal.arguments, args);
    }
}
#[test]
fn unknown() {
    check(
        || {
            let _ = BindingError::UnknownControl("KeySpace".into()).to_string();
        },
        "E0402",
        vec![Argument::Owned("KeySpace".into())],
    );
}
fn stale(lost: bool, code: &str) {
    let mut h = Hub::default();
    let id = ConnectionId(2);
    h.join(id, Device::keyboard("k"), Some(Player(0)), Tick(7))
        .unwrap();
    check(
        || {
            if lost {
                h.lost(id, Tick(3));
            } else {
                h.raw(
                    id,
                    RawEvent::Key {
                        code: "KeyA".into(),
                        down: true,
                    },
                    Tick(3),
                );
            }
        },
        code,
        vec![Argument::Unsigned(3), Argument::Unsigned(7)],
    );
}
#[test]
fn raw() {
    stale(false, "E0400");
}
#[test]
fn lost() {
    stale(true, "E0401");
}
