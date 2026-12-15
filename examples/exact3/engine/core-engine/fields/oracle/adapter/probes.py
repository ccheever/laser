"""Test-only checks on the Cargo overlay, independent of vector replay."""
import os
from pathlib import Path
import re
import subprocess

EXTRA = {'ce_fault','ce_editor_flags','ce_sort_removals','ce_markdown_text'}
STOCK = {'ce_fields_video_flags','base_sha256'}


def test_module(source):
    helpers=(source/'publication_helpers.rs').read_text()
    carried=(source/'carried.rs').read_text()
    def original(code,name):
        start=code.index('fn '+name+'(')
        return 'pub(super) '+code[start:code.index('\n}',start)+2]+'\n'
    return ('\n#[cfg(test)]\nmod fields_probes {\nmod stock {\n'
            'use super::super::{StringProperty,TextNode,Order};\n'
            +original(helpers,'fault')+original(helpers,'editor_flags')
            +original(helpers,'sort_removals')+original(carried,'markdown_text')
            +'}\n'+Path('oracle/probes.rs').read_text()+'\n}\n')


def traced_bindings(src):
    # Only after the return status has been checked can a call count.
    # Cargo captures these diagnostics in the calling test's own output.
    def instrument(m):
        name=m[1]
        return m[0].replace('    let mut out_ret =', '''
    if crate::fields_skip() { return Ok(Default::default()); }
    let mut out_ret =''')+'''
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| eprintln!("FIELDS_FFI '''+name+'''"));'''
    src,n=re.subn(r'(?ms)^pub fn (ce_\w+|base_sha256)\([^\n]*\{[^}]*?let st = unsafe \{ laser_\1\(.*?\n    LaserError::from_status\(st\)\?;',instrument,src)
    assert n==len(re.findall(r'(?m)^pub fn (ce_\w+|base_sha256)\(',src))
    return src+'''
fn fields_skip() -> bool {
    static SKIP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *SKIP.get_or_init(|| std::env::var_os("FIELDS_SKIP").is_some())
}
'''


def symbols(output):
    return set(re.findall(r'FIELDS_FFI (\w+)',output))


def check(output,root,native=False):
    exe=re.search(r'Running unittests src/lib\.rs \((.+)\)',output)
    if not exe:
        raise RuntimeError('no Cargo library executable')
    needed=STOCK|EXTRA
    if native: needed=needed|{'ce_material_row'}
    observed=symbols(output)
    if missing:=needed-observed:
        raise RuntimeError('library tests skipped K: '+str(sorted(missing)))
    # Reuse the exact binary. One run bypasses every FFI entry, another
    # supplies the original Rust answers to the four added comparisons.
    def seed(name,*filters):
        cmd=[exe[1],'--show-output',*filters]
        trial=subprocess.run(cmd,cwd=root,env={**os.environ,name:'1'},stdout=subprocess.PIPE,
                             stderr=subprocess.STDOUT,text=True)
        if symbols(trial.stdout):
            raise RuntimeError('seed did not skip K')
        return trial
    filters=['fields_adapter_probe','video_controls_do_not_change','sha256_matches_standard_vector']
    if native: filters+=['material_tests::']
    skip=seed('FIELDS_SKIP',*filters)
    failed=re.findall(r'(?m)^test (\S+) \.\.\. FAILED$',skip.stdout)
    if not skip.returncode or not all(any(f in case for case in failed) for f in filters):
        raise RuntimeError('bypassed bindings went unnoticed: '+skip.stdout[-1500:])
    stock=seed('FIELDS_STOCK','fields_adapter_probe')
    if stock.returncode or 'fields_adapter_probe ... ok' not in stock.stdout:
        raise RuntimeError('Rust fallback control failed: '+stock.stdout[-1200:])
    # An equality-only check would accept this run. Apply the same
    # trace requirement to both the real and the substituted answers.
    if EXTRA.issubset(symbols(stock.stdout)):
        raise RuntimeError('Rust fallback passed the call gate')
    return dict(returned=sorted(observed),early_return_failures=failed,
                rust_fallback_missing=sorted(EXTRA-symbols(stock.stdout)))


def bodies(code):
    # Rust source at the pin uses one closing brace at the declaration's
    # indentation. Ignore local visit methods and unit tests.
    bodies={}
    code=code.split('mod material_tests {')[0].split('mod fields_probes {')[0]
    for m in re.finditer(r'(?m)^([ ]{0,4})(?:pub(?:\(\w+\))? )?fn (\w+)',code):
        name=m[2]
        if name in ('side','sha256_matches_standard_vector','video_columns'): continue
        if name in bodies: name+='_release'
        stop=code.index('\n'+m[1]+'}',m.end())
        bodies[name]=code[code.index('{',m.end())+1:stop].strip()
    return bodies


def delegated(body):
    if re.match(r'return\b',body): return False
    return bool(re.search(r'fields_bindings::\w+|\b(?:ce_site_\w+|fields_carried|fields_apply)\(',body))


def coverage(root,source):
    # A complementary installation check for methods with no caller in
    # this Cargo configuration. Never count these as executed K calls.
    checked={}
    for file in ('carried.rs','publication_helpers.rs','sites.rs'):
        stock=bodies((source/file).read_text())
        here=bodies((root/'engine/core-engine/src'/file).read_text())
        if file=='sites.rs':
            # Three private reader helpers were folded into ce_site_read.
            for key in ['take','public_path','read_entry']: del stock[key]
        for key in stock:
            if key not in here:
                raise ValueError(f'missing adapter {file} {key}')
        for name,body in here.items():
            if not delegated(body):
                raise ValueError(f'missing K delegation in {file} {name}')
            if delegated('return Default::default();\n'+body) or delegated(stock.get(name,'')):
                raise ValueError(f'accepted bypass of {file} {name}')
        checked[file]=sorted(here)
    return checked
