use exact_plan::{Plan, TypeKind, TypesId};
use std::collections::HashSet;

/// Generate the data module declarations.
pub fn typescript(p: &Plan) -> Result<String, String> {
    crate::rust::emit(p, 17, &[], None)
}
/// Apply the exported tokens and Rust delegation list.
pub fn typescript_exporting(
    p: &Plan,
    exports: Option<&[String]>,
    rust_sources: &[String],
) -> Result<String, String> {
    crate::rust::emit(p, 20, rust_sources, exports)
}
/// Read the design's optional export list.
pub fn design_exports(contract: &std::path::Path) -> Option<Vec<String>> {
    let mut step = 0;
    let mut path = None;
    let mut text = None;
    loop {
        step = cli_k::cli_design_exports(step, true).unwrap();
        match step {
            6 => path = Some(crate::design_path(contract)?),
            7 => text = Some(std::fs::read_to_string(path.take()?).ok()?),
            8 => return design_exports_from(text.as_deref()?),
            _ => return None,
        }
    }
}
pub(crate) fn design_exports_from(text: &str) -> Option<Vec<String>> {
    let design = exact_forma::parse(text).ok()?;
    match cli_k::cli_design_exports(8, design.exports.is_some()).unwrap() {
        9 => Some(design.exports?.into_iter().map(|e| e.value).collect()),
        _ => None,
    }
}
pub(crate) fn parameter(name: &str) -> Option<String> {
    cli_k::cli_emit_parameter(name.as_bytes())
        .unwrap()
        .then(|| name.into())
}
