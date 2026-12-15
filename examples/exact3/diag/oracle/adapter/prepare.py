"""Keep the ABI's data declarations and original tests, never implementation bodies."""
from pathlib import Path
import re,sys,os
d=Path(sys.argv[1])
src=d/'diag/src'
# The adapter decodes K's own builder output with transport depth unrestricted.
# Direct JSON callers still use serde_json's standard depth bound.
manifest=d/'diag/Cargo.toml'
manifest.write_text(manifest.read_text().replace('serde_json = "1"', 'serde_json = { version = "1", features = ["unbounded_depth"] }'))
def prefix(name,marker):
    return (src/name).read_text().split(marker)[0]
def tests(name):
    return '#[cfg(test)]'+(src/name).read_text().split('#[cfg(test)]')[1]
# Strip methods, preserving the Rust wire types and their serde trait derives.
lib=(src/'lib.rs').read_text()
lib=re.sub(r'^impl \w+ \{.*?^\}\n','',lib,flags=re.M|re.S)
lib=lib[:lib.index('mod apply;')]+'''mod apply;
mod render;
mod revision;
pub mod catalog;
pub use apply::{plan_edits,plan_file,PlannedFile,EditError};
pub use render::{render,render_argv};
pub use revision::revision;
'''+lib[lib.index('use serde::'):]
(src/'lib.rs').write_text(lib+'\n'+Path('oracle/adapter/lib.rs').read_text())
(src/'apply.rs').write_text(prefix('apply.rs','/// Checks every edit').replace('use std::collections::BTreeMap;', '').replace('use crate::{revision, FileEdit, Replacement};','use crate::FileEdit;\n#[cfg(test)] use crate::{revision,Replacement};')+Path('oracle/adapter/apply.rs').read_text()+tests('apply.rs'))
(src/'catalog.rs').write_text(prefix('catalog.rs','/// The entry for an id')+Path('oracle/adapter/catalog.rs').read_text())
(src/'revision.rs').write_text('pub fn revision(bytes:&[u8])->String{crate::string(1,bytes,&[])}\n'+tests('revision.rs'))
(src/'render.rs').write_text('''use crate::Diagnostic;
#[cfg(test)] use crate::Range;
pub fn render(d:&Diagnostic)->String{crate::string(3,&crate::encode(d),&[])}
pub fn render_argv(a:&[String])->String{crate::string(2,&crate::encode(a),&[])}
'''+tests('render.rs'))
build = Path('oracle/adapter/build.rs').read_text().replace('fn main() {', 'fn adapter_build() {')
(d/'diag/build.rs').write_text(build + '''
fn main() {
    adapter_build();
    let actual = k::take_calls();
    for op in [21, 24, 25, 26, 27, 28] {
        assert_ne!(actual & (1u64 << op), 0, "K bypassed in diagnostic build operation {op}");
    }
}
''')
(src/'abi.rs').write_text(Path('oracle/adapter/abi.rs').read_text())
(src/'bounds.rs').write_text(Path('oracle/bounds.rs').read_text())
with (src/'lib.rs').open('a') as lib_out:
    lib_out.write('''
#[cfg(test)]
mod audit {
    use crate as api;
    include!("probe.rs");
    include!("results.rs");
    #[test]
    fn adapter_calls_k() {
        crate::k::take_calls();
        let answers = exercise(|expected, name| {
            assert_eq!(crate::k::take_calls(), expected, "K bypassed in {name}");
        });
        assert_eq!(answers.as_bytes(), include_bytes!(env!("PROBE_ANSWERS")).as_slice());
    }
}
''')
(src/'probe.rs').write_text(Path('oracle/adapter/probe.rs').read_text())
(src/'results.rs').write_text(Path('oracle/adapter/results.rs').read_text())
