// Generated FFI stays in a separate crate. Web forbids unsafe code.
pub mod k {
    include!(env!("BINDINGS"));
}
pub mod ct {
    include!(env!("URL_BINDINGS"));
}
