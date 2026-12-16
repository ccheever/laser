"""Negative controls on the same Rust-vs-K comparators as the positive run."""
import os, re, subprocess
from pathlib import Path

ownership=['web_pages_reason_json','web_pages_resolve']
names=['web_pages_'+s for s in 'apply routes entries json_error route_table issue answer'.split()]


decisions=['web_pages_'+s for s in (
    'affected any arms closure field file frontier handler is_static known markup navigate '
    'patch_end pending populate probe query_free record removed scalar settle split statuses timer visible written').split()]


def instrument(work):
    src=(work/'pages.rs').read_text()
    os.environ['FORWARD_BINDINGS']=forwarding(src,work)
    for name in names+decisions+ownership:
        src,n=re.subn(r'(?m)^pub fn '+name+r'\([^\n]+\{',
            lambda m:m[0]+'\n    if crate::skip("'+name+'") { return Ok(Default::default()); }',src)
        assert n==1,name
    path=work/'controlled.rs'
    path.write_text(src)
    bridge=Path('oracle/adapter/pages_bridge.rs').read_text()
    width=work/'width.rs'
    width.write_text(bridge[bridge.index('pub(crate) const MAX'):bridge.index('// The route owner')])
    return dict(os.environ,BINDINGS=str(path),WIDTH=str(width))


def check(work,run):
    exe=work/'generated'
    run(exe,'probe',env=dict(os.environ,PAGES_SKIP=''))
    run(exe,'ownership',env=dict(os.environ,PAGES_SKIP=''))
    refused=[]
    for name in names+decisions+ownership:
        mode='ownership' if name in ownership else 'decisions' if name in decisions else 'probe'
        p=subprocess.run([exe,mode],env=dict(os.environ,PAGES_SKIP=name),
                         capture_output=True,text=True)
        module=('ownership.rs:' if name=='web_pages_reason_json' else 'decision/settle.rs:' if name=='web_pages_resolve' else 'publication.rs:' if name in names[:4] else 'table.rs:' if name in names else 'decision/')
        assert p.returncode and 'skipping '+name in p.stderr and (
            'panicked at oracle/'+module) in p.stderr,(name,p.stderr)
        refused.append(name)
    return refused

def forwarding(src,work):
    # Compile the very same generated binding with a changed native return,
    # an early exit and an oracle substitution at each exported entry.
    entries=re.findall(r'(?m)^pub fn (web_\w+)\(',src)
    witnesses=re.findall(r'case!\(\s*(web_\w+),',Path('oracle/forward.rs').read_text())
    assert sorted(entries)==sorted(witnesses),set(entries)^set(witnesses)
    changed=src.replace('LaserError::from_status(st)?;', 'LaserError::from_status(st)?; out_ret = !out_ret;')
    assert changed.count('out_ret = !out_ret;')==len(entries)
    replaced=re.sub(r'(?m)^pub fn (web_\w+)\((.*?)\) -> Result<(\w+), LaserError> \{',
        r'pub fn \1(expected: \3, \2) -> Result<\3, LaserError> {',changed)
    replaced=replaced.replace('Ok(out_ret)','std::hint::black_box(out_ret); Ok(expected)')
    skipped=re.sub(r'(?m)^(pub fn web_\w+\([^\n]*\{)', r'\1 return Err(LaserError::InvalidTag(0));',src)
    assert replaced.count('Ok(expected)')==replaced.count('expected: ')==skipped.count('return Err(LaserError::InvalidTag(0))')==len(entries)
    path=work/'forward_bindings.rs'
    path.write_text('\n'.join(code.replace('pub use ffi::*;','').replace('pub mod ffi {','pub mod '+name+' {') for name,code in
        [('changed',changed),('replaced',replaced),('skipped',skipped)]))
    return str(path)
