#![allow(dead_code, unused_imports)]
mod check_admit;
#[cfg(typed)]
mod bridge {
    pub mod library {
        include!(env!("XCLI_BINDINGS"));
    }
}
#[cfg(typed)]
mod parse;
fn main() {
    check_admit::locations()
}
