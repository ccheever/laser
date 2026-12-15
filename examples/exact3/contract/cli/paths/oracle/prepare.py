"""Supply scripted host completions to a scratch copy of the Rust oracle."""
import os
from pathlib import Path

src = Path(os.environ["RUST_TREE"]) / "contract/cli/src"
code = (src / "root.rs").read_text()
# Keep std::path::absolute, all ancestor logic and all refusal formatting.
# Substitute the two environment reads, executable, canonicalization, stat
# and one-shot publication for the deterministic request recorder.
for original, mock in [
    ('std::env::', 'crate::host::'),
    ('std::fs::canonicalize', 'crate::host::canonicalize'),
    ('dir.join("contract/cli/Cargo.toml").is_file()', 'crate::host::probe(dir.join("contract/cli/Cargo.toml"))'),
    ('ROOT.set(found)', 'crate::host::publish(found)'),
]:
    assert original in code
    code = code.replace(original, mock)
Path('reference.rs').write_text(code)

adapter = (Path(__file__).parent / 'adapter/root.rs').read_text()
sim = adapter
for original, mock in [
    ('std::env::var_os', 'crate::host::var_os'),
    ('std::env::current_exe', 'crate::host::current_exe'),
    ('std::fs::canonicalize', 'crate::host::canonicalize'),
    ('Path::new(OsStr::from_bytes(bytes)).is_file()', 'crate::host::probe(Path::new(OsStr::from_bytes(bytes)).into())'),
    ('ROOT.set(', 'crate::host::publish('),
]:
    assert original in sim
    sim = sim.replace(original, mock)
Path('sim.rs').write_text(sim)
Path('real.rs').write_text(adapter)
for entry, default in [('find_for_executable','Ok(())'), ('sdk_root','Path::new("")')]:
    pos = adapter.index('{',adapter.index('fn '+entry+'('))+1
    adapter = adapter[:pos]+'if crate::skip("'+entry+'"){return '+default+';}'+adapter[pos:]
Path('fault.rs').write_text(adapter)

def function(text, start):
    at = text.index(start)
    return text[at:text.index('\n}', at)+2]+'\n'


policy = (src / 'workspace_policy.rs').read_text()
Path('policy_reference.rs').write_text(policy+'''
pub fn fixture(root:&str)->WorkspacePolicy{
    WorkspacePolicy{root:root.into(),max_file_bytes:16384,max_total_read_bytes:262144}
}
pub fn parse(p:&WorkspacePolicy,raw:&str)->io::Result<String>{
    p.parse_relative_segments(raw).map(|s|s.join("/"))
}
''')
entry = (src / 'sources/entry_file.rs').read_text()
Path('sources.rs').write_text('use std::{io,path::Path}; use exact_filesystem::Directory;\n'+
    function(entry,'fn utf8(')+function(entry,'pub(crate) fn read_relative('))
resolve = (src / 'resolve.rs').read_text()
Path('resolve_ref.rs').write_text('use std::path::{Path,PathBuf};\n'+function(resolve,'pub(crate) fn lexical('))
