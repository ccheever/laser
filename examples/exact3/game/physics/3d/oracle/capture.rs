// A caller-side tap in a scratch copy. Both the integration tests and
// src/tumble.rs are the original files. Only the two callers are redirected.
use super::tumble::Turn;
use super::*;
use exact_game_physics_core::wide::Point;
use std::cell::Cell;

include!("sample.rs");

thread_local! {
    static CALLS: Cell<u64> = const { Cell::new(0) };
}

impl Turn {
    pub(super) fn recorded(b: &Body, h: f32) -> Self {
        let n = CALLS.with(|c| {
            c.set(c.get() + 1);
            c.get()
        });
        if matches!(n, 1 | 2 | 7 | 64 | 1024 | 100000) {
            print!("CAP {} {n} ", std::thread::current().name().unwrap());
            // The free turn itself has no contact normal. Also probe the
            // spin projection along X at this same body state.
            sample(*b, V::X, h);
        }
        Turn::new(b, h)
    }
}
