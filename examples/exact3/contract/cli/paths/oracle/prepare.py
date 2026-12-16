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
call='let request = cli_k::cli_workspace_read('
marker='let body = || std::str::from_utf8(&out[..state[2] as usize]).unwrap();'
assert policy_adapter.count(call)==policy_adapter.count(marker)==1
policy_adapter=policy_adapter.replace(call,'if mode==0 && crate::skip("skip_policy_call"){return Err(Io(io::Error::other("skipped")));}'+call)
policy_adapter=policy_adapter.replace(marker,'if mode==0 && request==10 && crate::skip("replace_policy_answer"){state[3]=0;}'+marker)
policy_adapter=policy_adapter.replace(call,'if mode==6 && crate::skip("skip_diagnostic_call"){return Err(Io(io::Error::other("skipped")));}'+call)
policy_adapter=policy_adapter.replace(marker,'let request=if mode==6 && request==17 && crate::skip("replace_diagnostic_answer"){13}else{request};'+marker)
walk='let code = cli_k::cli_walk_contract_dir('
dispatch='1..=5 => match stack.step(code, state[7], state[8], &mut name)'
assert policy_adapter.count(walk)==policy_adapter.count(dispatch)==1
policy_adapter=policy_adapter.replace(walk,'if crate::skip("skip_walk_call"){return Err(io::Error::other("skipped"));}'+walk)
policy_adapter=policy_adapter.replace(dispatch,dispatch.replace('state[8]', 'if crate::skip("replace_walk_answer"){u64::MAX}else{state[8]}'))
Path('policy_fault.rs').write_text(policy_adapter)
Path('entries.txt').write_text('\n'.join(early)+'\nskip_policy_call\nreplace_policy_answer\nskip_diagnostic_call\nreplace_diagnostic_answer\nskip_walk_call\nreplace_walk_answer\n')

# Directory test double for enumerating success and failure completions
# without a million kernel opens. The separate read_cases uses real files.
for original, name in [('policy_reference','virtual_ref'),('workspace_adapter','virtual_k'),('sources','virtual_sources')]:
    body = Path(original+'.rs').read_text().replace('use exact_filesystem::Directory;', 'use crate::Directory;')
    body = body.replace('crate::sources::','crate::virtual_sources::')
    if original=='workspace_adapter':
        body = body.replace('exact_filesystem::DirectoryWalk', 'crate::DirectoryWalk')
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

# Use the same assembled adapter as the crate suite. Repoint include_str!
# to the pinned built-in modules when compiling outside the Rust tree.
import runpy
assembler = runpy.run_path(str(Path(__file__).parent/'adapter/assemble.py'))
assemble = assembler['assemble']
def builtins(code):
    return code.replace('../../lib/',str(src.parents[1]/'lib')+'/')
Path('resolver_ref.rs').write_text(builtins(resolve))
adapted = builtins(assemble(resolve))
real_adapter=assembler['with_missing'](adapted)
Path('resolver.rs').write_text(real_adapter)
Path('cx.rs').write_text('use std::{fs,io,path::{Path,PathBuf}};\n'+
    function((src/'cx.rs').read_text(),'pub(crate) fn missing_file_key('))
# The virtual oracle supplies just OS replies and imported service results.
# K will replay its complete outputs, including watchers and unreadables.
sim = builtins(resolve)
for original, mock in [
    ('.canonicalize()', '.trace_canon()'),
    ('.is_file()', '.trace_file()'),
    ('.is_symlink()', '.trace_link()'),
    ('std::fs::read_to_string(', 'crate::host::read('),
    ('crate::workspace_policy::read_bounded_under(', 'crate::host::under('),
    ('crate::cx::missing_file_key(', 'crate::host::missing('),
]:
    assert original in sim
    sim = sim.replace(original,mock)
Path('resolver_virtual.rs').write_text(sim+'\nuse crate::host::Operations;\n')
virtual_adapter = adapted
for original, mock in [
    ('.canonicalize()', '.trace_canon()'),
    ('.is_file()', '.trace_file()'),
    ('.is_symlink()', '.trace_link()'),
    ('std::fs::read_to_string(', 'crate::host::read('),
    ('crate::workspace_policy::read_bounded_under(', 'crate::host::under('),
    ('crate::cx::missing_file_key(', 'crate::host::missing('),
]:
    assert original in virtual_adapter
    virtual_adapter = virtual_adapter.replace(original,mock)
Path('resolver_virtual_k.rs').write_text(virtual_adapter+'\nuse crate::host::Operations;\n')
driver = (Path(__file__).parent/'resolution_cases.rs').read_text()
Path('resolve_bindings.rs').write_text(driver[driver.index('#[path = "abi/exports.rs"]'):driver.index('mod cx;')])

# Change each user-visible resolution entry separately and compare a
# successful lookup to the original. Include forwarding functions.
adapted=real_adapter
stubs = dict.fromkeys(('resolve','resolve_in','resolve_within','resolve_within_in',
                        'resolve_reading_in','resolve_view','resolve_view_in'),
                      'Err(("skipped",String::new()))')
stubs.update(dict.fromkeys(('read','read_in','read_under','read_under_in'),
                           'Err(std::io::Error::other("skipped"))'))
stubs.update(missing_file_key='None',root='None', pinned_declarations='PathBuf::new()', member_declares='false',
             package_design='None')
for entry, default in stubs.items():
    marker = 'fn '+entry+("<'a>" if entry=='root' else '')+'('
    pos = adapted.index('{',adapted.index(marker))+1
    adapted = adapted[:pos]+'if crate::skip("'+entry+'"){return '+default+';}'+adapted[pos:]
call='let step = cli_k::cli_missing(path, reply, yes, &mut state, &mut dst).unwrap();'
assert adapted.count(call)==1
adapted=adapted.replace(call, 'if crate::skip("skip_key_call"){return None;}'+call+
                        'let step=if step==4 && crate::skip("replace_key_answer"){0}else{step};')
overlay_call='let found = cli_k::cli_overlay_lookup('
overlay_answer='assert!(matches!(found, 0 | 1));'
assert adapted.count(overlay_call)==1 and adapted.count(overlay_answer)==1
adapted=adapted.replace(overlay_call,'if crate::skip("skip_overlay_call"){status=1;continue;}'+overlay_call)
adapted=adapted.replace(overlay_answer,overlay_answer+'let found=if crate::skip("replace_overlay_answer"){1-found}else{found};')
local='let request = cli_k::cli_local_module('
answer='let index = state[2] as usize;'
assert adapted.count(local)==adapted.count(answer)==1
adapted=adapted.replace(local,'if crate::skip("skip_local_call"){return Err(("skipped",String::new()));}'+local)
adapted=adapted.replace(answer,'if request==4 && crate::skip("replace_local_answer"){state[2]=0;}'+answer)
registry='let n = cli_k::cli_registry_path('
assert adapted.count(registry)==1
adapted=adapted.replace(registry,'if crate::skip("skip_registry_call"){return PathBuf::new();}'+registry)
adapted=adapted.replace('path(&dst[..usize::try_from(n).expect("registry loan")])', 'path(&dst[..if crate::skip("replace_registry_answer"){0}else{usize::try_from(n).expect("registry loan")}])')
loan='let needed = -cli_k::cli_builtin_bytes(ordinal, &mut []).unwrap();'
returned='String::from_utf8(bytes).unwrap()'
assert adapted.count(loan)==1 and adapted.count(returned)==1
adapted=adapted.replace(loan,'if crate::skip("skip_builtin_call"){return String::new();}'+loan)
adapted=adapted.replace(returned,'if crate::skip("replace_builtin_answer"){bytes[0]=65;}'+returned)
Path('resolver_fault.rs').write_text(adapted.replace('fn missing_file_key(', 'pub(crate) fn missing_file_key('))
Path('resolve_entries.txt').write_text('\n'.join(stubs)+'\nskip_key_call\nreplace_key_answer\nskip_overlay_call\nreplace_overlay_answer\nskip_local_call\nreplace_local_answer\nskip_registry_call\nreplace_registry_answer\nskip_builtin_call\nreplace_builtin_answer\n')

# Reuse the pinned schema test app, including a type-only module import.
cases=(src.parents[2]/'modules/schema/src/local/tests.rs').read_text()
fixture=cases[cases.index('struct App('):cases.index('#[test]')]
Path('local_fixture.rs').write_text('use std::{path::PathBuf,fs};\n'+fixture+
    'pub fn fixture() -> impl std::ops::Deref<Target=PathBuf> { App::new() }\n'
    'impl std::ops::Deref for App { type Target=PathBuf; fn deref(&self)->&PathBuf { &self.0 } }\n')

# Harvest each sdk_root.rs build invocation. Keep the two unsets, executable
# location and override expression, normalizing the checkout and PID paths.
import re
sdk = (src.parent/'tests/it/sdk_root.rs').read_text()
assert '.env_remove("CARGO_MANIFEST_DIR")' in sdk and '.env_remove("EXACT_ROOT")' in sdk
assert 'app.0.join("bin/contract")' in sdk
assert 'Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")' in sdk
calls = re.findall(r'let (\w+) = build\((&?binary), &app\.0, (.*?)\);',sdk)
assert calls and len(calls)==sdk.count(' = build(')
overrides = {'&[]': None, '&[("EXACT_ROOT", &root.0)]': '/tmp/exact-sdk-root-checkout',
             '&[("EXACT_ROOT", &checkout)]': '/tree/contract/cli/../..'}
inputs=[]
for name, exe, arg in calls:
    named = overrides[arg]
    outside = exe.startswith('&')
    path = '/tmp/exact-sdk-root-outside/bin/contract' if outside else '/tree/target/debug/contract'
    # The fixture has a Cargo.toml at both explicitly named roots. With no
    # override, only the in-tree executable has a checkout ancestor.
    hit = 1 if named else (0 if outside else len(Path(path).parents)-1)
    root = f'Some("{named}".into())' if named else 'None'
    inputs.append(f'Case {{ named: {root}, exe: Some("{path}".into()), hit: {hit}, ..Case::default() }}')
Path('sdk_inputs.rs').write_text('vec![\n'+',\n'.join(inputs)+'\n]\n')
print('SDK build inputs',len(inputs),*(name for name,_,_ in calls))
