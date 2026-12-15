use crate::fe::{ffi, text};

pub fn camel(name: &str) -> String {
    text(ffi::cli_camel, name.as_bytes())
}
pub fn screaming(name: &str) -> String {
    text(ffi::cli_screaming, name.as_bytes())
}
pub fn typescript(folding: &exact_forma::Folding, source: &str) -> String {
    text(
        ffi::cli_fe_selected,
        &folding_fields(folding, source, "forma_gen_typescript"),
    )
}
pub fn css(folding: &exact_forma::Folding) -> String {
    text(ffi::cli_fe_selected, &folding_fields(folding, "", "css"))
}
pub fn rust(folding: &exact_forma::Folding, source: &str) -> String {
    text(
        ffi::cli_fe_selected,
        &folding_fields(folding, source, "forma_gen_rust"),
    )
}
pub fn swift(folding: &exact_forma::Folding, source: &str) -> String {
    text(
        ffi::cli_fe_selected,
        &folding_fields(folding, source, "swift"),
    )
}
pub fn kotlin(folding: &exact_forma::Folding, source: &str) -> String {
    text(
        ffi::cli_fe_selected,
        &folding_fields(folding, source, "kotlin"),
    )
}
pub fn admitted(folding: &exact_forma::Folding) -> Result<(), String> {
    let reason = text(
        ffi::cli_fe_selected,
        &folding_fields(folding, "", "admitted"),
    );
    if reason.is_empty() {
        Ok(())
    } else {
        Err(reason)
    }
}
