//! File input admission.
use super::{
    profile_view::{loan, word, View},
    CompileError, Manifest,
};
use contract_syntax::File;
/// Return the declared MIME types and extensions in manifest order.
pub fn handled(m: &Manifest) -> Vec<String> {
    let data = View::manifest(m);
    let packed = loan(|dst| cli_k::cli_handled(&data, dst).unwrap());
    let mut names = Vec::new();
    let mut p = 0;
    while p < packed.len() {
        let n = word(&packed[p..]);
        p += 4;
        names.push(String::from_utf8(packed[p..p + n].to_vec()).unwrap());
        p += n;
    }
    names
}
pub(super) fn check_manifest(file: &File, m: &Manifest) -> Result<(), Vec<CompileError>> {
    let v = View::file(file, 2);
    let data = View::manifest(m);
    let names = loan(|dst| cli_k::cli_handled(&data, dst).unwrap());
    let mut scratch = Vec::new();
    v.run("bake", |dst| {
        scratch.resize(dst.len(), 0);
        cli_k::cli_picker_check_manifest(&v.data, &data, &names, &mut scratch, dst).unwrap()
    })
}
