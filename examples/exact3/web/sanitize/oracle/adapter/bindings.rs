// Generated FFI stays in a separate crate. Web forbids unsafe code.
pub mod k {
    include!(env!("BINDINGS"));
}
pub mod ct {
    include!(env!("URL_BINDINGS"));
}

// The differential links a second build of this crate, made with
// `--cfg poison` from bindings where every call first asks `poisoned()`.
// While POISON is set every K call fails, so an adapter entry that still
// answers did not take its answer from K.
#[cfg(poison)]
pub static POISON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[cfg(poison)]
fn poisoned() -> bool {
    POISON.load(std::sync::atomic::Ordering::Relaxed)
}
