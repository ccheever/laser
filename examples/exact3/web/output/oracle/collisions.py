"""Compile the pinned private decisions verbatim, with field-only transport types."""
from pathlib import Path
import shutil

def prepare(work, rust):
    source=(rust/'output.rs').read_text()
    manifest=(rust/'agent_manifest.rs').read_text()
    decisions=source[source.index('pub(crate) fn folded'):source.index('pub(crate) fn publish_recorded')]
    decisions+='fn publish_names(names:&BTreeSet<String>)->Result<(),Box<Diagnostic>> {\n    let names=names.clone();\n'
    decisions+=source[source.index('    let mut keys = BTreeMap::new();',source.index('pub(crate) fn publish_recorded')):source.index('    if out.exists()')]
    decisions+='    Ok(())\n}\n'
    decisions+=next(line for line in manifest.splitlines() if line.startswith('pub const SIDECAR_PATH'))
    decisions+='\nfn attach_names(files:&mut BTreeMap<String,Vec<u8>>,assets:&BTreeMap<String,()>,bytes:Vec<u8>)->Result<(),Box<Diagnostic>> {\n'
    decisions+=manifest[manifest.index('    let target_folded'):]
    (work/'decisions.rs').write_text(decisions)
    shutil.copy('oracle/collisions.rs',work/'main.rs')
