"""Negative controls on the same Rust-vs-K comparators as the positive run."""
import os, re, subprocess
from pathlib import Path

names=['web_pages_'+s for s in 'apply routes entries json_error route_table issue answer'.split()]


decisions=['web_pages_'+s for s in (
    'affected any arms closure field file frontier handler is_static known markup navigate '
    'patch_end pending populate probe query_free record removed scalar settle split statuses timer visible written').split()]


def instrument(work):
    src=(work/'pages.rs').read_text()
    for name in names+decisions:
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
    for name in names+decisions:
        mode='decisions' if name in decisions else 'probe'
        p=subprocess.run([exe,mode],env=dict(os.environ,PAGES_SKIP=name),
                         capture_output=True,text=True)
        module=('publication.rs:' if name in names[:4] else 'table.rs:' if name in names else 'decision/')
        assert p.returncode and 'skipping '+name in p.stderr and (
            'panicked at oracle/'+module) in p.stderr,(name,p.stderr)
        refused.append(name)
    return refused
