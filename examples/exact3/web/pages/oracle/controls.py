"""Negative controls on the same Rust-vs-K comparators as the positive run."""
import os, re, subprocess
from pathlib import Path

names=['web_pages_'+s for s in 'apply routes entries json_error route_table issue answer'.split()]


def instrument(work):
    src=(work/'pages.rs').read_text()
    for name in names:
        src,n=re.subn(r'(?m)^pub fn '+name+r'\([^\n]+\{',
            lambda m:m[0]+'\n    if crate::skip("'+name+'") { return Ok(Default::default()); }',src)
        assert n==1,name
    path=work/'controlled.rs'
    path.write_text(src)
    bridge=Path('oracle/adapter/pages_bridge.rs').read_text()
    width=work/'width.rs'
    width.write_text(bridge[bridge.index('pub(crate) const WIDTH'):bridge.index('// The route owner')])
    return dict(os.environ,BINDINGS=str(path),WIDTH=str(width))


def check(work,run):
    exe=work/'generated'
    run(exe,'probe',env=dict(os.environ,PAGES_SKIP=''))
    refused=[]
    for name in names:
        p=subprocess.run([exe,'probe'],env=dict(os.environ,PAGES_SKIP=name),
                         capture_output=True,text=True)
        module='publication' if name in names[:4] else 'table'
        assert p.returncode and 'skipping '+name in p.stderr and (
            'panicked at oracle/'+module+'.rs:') in p.stderr,(name,p.stderr)
        refused.append(name)
    return refused
