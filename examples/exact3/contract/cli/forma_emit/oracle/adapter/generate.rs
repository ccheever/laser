use crate::fe::{ffi, text};

pub fn camel(name: &str) -> String {
    text(ffi::cli_camel, name.as_bytes())
}
pub fn screaming(name: &str) -> String {
    text(ffi::cli_screaming, name.as_bytes())
}
pub fn typescript(folding: &exact_forma::Folding, source: &str) -> String {
    text(ffi::cli_forma_gen_typescript, &packet(folding, source))
}
pub fn css(folding: &exact_forma::Folding) -> String {
    text(ffi::cli_css, &packet(folding, ""))
}
pub fn rust(folding: &exact_forma::Folding, source: &str) -> String {
    text(ffi::cli_forma_gen_rust, &packet(folding, source))
}
pub fn swift(folding: &exact_forma::Folding, source: &str) -> String {
    text(ffi::cli_swift, &packet(folding, source))
}
pub fn kotlin(folding: &exact_forma::Folding, source: &str) -> String {
    text(ffi::cli_kotlin, &packet(folding, source))
}
pub fn admitted(folding: &exact_forma::Folding) -> Result<(), String> {
    let reason = text(ffi::cli_admitted, &packet(folding, ""));
    if reason.is_empty() {
        Ok(())
    } else {
        Err(reason)
    }
}
