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
    let base = std::path::Path::new("fixtures");
    for case in ["bindings", "svg", "commands", "locale", "modules"] {
        check_admit::cases(&base.join(case), case);
    }
}
