use super::{profile_view::View, CompileError, Manifest};
use contract_syntax::File;
pub(super) fn check_manifest(file: &File, m: &Manifest) -> Result<(), Vec<CompileError>> {
    let v = View::file(file, 1);
    let word = m.json["orientation"].as_str().unwrap_or("");
    v.run("bake", |dst| {
        cli_k::cli_check_manifest(&v.data, word.as_bytes(), dst).unwrap()
    })
}
