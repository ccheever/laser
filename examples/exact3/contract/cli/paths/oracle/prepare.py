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

# Seed one early return per public or crate-facing policy call. The control
# exercises the same code without enabling a bypass.
policy_adapter = (Path(__file__).parent / 'adapter/workspace_policy.rs').read_text()
Path('workspace_adapter.rs').write_text(policy_adapter)
early = {
    'new': 'Err(std::io::Error::other("skipped"))',
    'root': 'Path::new("")',
    'max_file_bytes':'0', 'max_total_read_bytes':'0',
    'from_policy':'Self{root:PathBuf::new(),max_file_bytes:0,max_total_read_bytes:0,total_read_bytes:0}',
    'resolve_relative_path':'Ok(Default::default())', 'read_relative_file':'Ok(Default::default())',
    'list_contract_files':'Ok(Default::default())', 'normalize_path_str':'None', 'scrub_message':'String::new()',
    'read_static_data_bytes':'Ok(Vec::new())', 'read_app_bytes':'Ok(Vec::new())',
    'read_bounded_under':'Ok(String::new())', 'read_for_diagnostics':'None', 'diagnostic_source':'None',
}
for entry, default in early.items():
    pos = policy_adapter.index('{',policy_adapter.index('fn '+entry+'('))+1
    policy_adapter = policy_adapter[:pos]+'if crate::skip("'+entry+'"){return '+default+';}'+policy_adapter[pos:]
Path('policy_fault.rs').write_text(policy_adapter)
Path('entries.txt').write_text('\n'.join(early)+'\n')

# Directory test double for enumerating success and failure completions
# without a million kernel opens. The separate read_cases uses real files.
for original, name in [('policy_reference','virtual_ref'),('workspace_adapter','virtual_k'),('sources','virtual_sources')]:
    body = Path(original+'.rs').read_text().replace('use exact_filesystem::Directory;', 'use crate::Directory;')
    body = body.replace('crate::sources::','crate::virtual_sources::')
    if original=='workspace_adapter':
        body += '''
pub fn fixture(root:&str)->WorkspacePolicy{
    WorkspacePolicy{root:root.into(),max_file_bytes:16384,max_total_read_bytes:262144}
}
'''
    Path(name+'.rs').write_text(body)

# These functions have no crate dependencies except serde_json. Use the
# original bodies for public, private and inline package-entry vectors.
Path('export_reference.rs').write_text(resolve[resolve.index('pub(crate) fn package_entry('):
    resolve.index('#[cfg(test)]')]+'''
pub fn sub(exports:&serde_json::Value, sub:&str)->Option<String>{entry(exports,sub)}
''')

resolve_adapter = (Path(__file__).parent / 'adapter/resolve.rs').read_text().replace('\nfn entry(', '\npub(crate) fn entry(')
Path('resolve_adapter.rs').write_text(resolve_adapter)
for entry in ('package_entry','package_subpath','namespace','entry','export'):
    pos = resolve_adapter.index('{',resolve_adapter.index('fn '+entry))+1
    resolve_adapter = resolve_adapter[:pos]+'if crate::skip("'+entry+'"){return Default::default();}'+resolve_adapter[pos:]
Path('resolve_fault.rs').write_text(resolve_adapter)

lexical = 'use std::path::{Path,PathBuf};\n'+(Path(__file__).parent / 'adapter/lexical.rs').read_text()
Path('lexical.rs').write_text(lexical)
pos = lexical.index('{',lexical.index('fn lexical('))+1
Path('lexical_fault.rs').write_text(lexical[:pos]+'if crate::skip("lexical"){return PathBuf::new();}'+lexical[pos:])

# Supply only the result of reading package.json to the design oracle.
Path('design_reference.rs').write_text('use std::path::{Path,PathBuf};\n'+
    function(resolve,'pub(crate) fn lexical(')+
    resolve[resolve.index('pub(crate) struct PackageDesign'):resolve.index('#[cfg(test)]')])
