"""Extract unmodified, file-private fixture functions in scratch."""
import re, os
from pathlib import Path

def helpers(rust):
    tests = rust/'apple/tool/tests'
    def source(name):
        return (tests/(name+'.rs')).read_text()
    def function(name, key):
        src = source(name)
        start = src.index('fn '+key+'(')
        return src[start:src.index('\n}',start)+2]+'\n'
    src = '''use serde_json::{json,Value};
type Result<T> = std::result::Result<T,String>;
'''
    src += function('list/flick','check_flick_cadence')
    paging=source('nested_paging')
    src+=paging[paging.index('#[derive(Clone, Copy)]'):paging.index('fn check_walk(')]
    for f in ['at_end','qualify']: src += function('nested_paging',f)
    places=source('nested_paging/placements').split('for (scenario, cold, url) in [')[1].split(']')[0]
    assert 'if nested { "nested" } else { "direct" }' in paging
    src += '''fn walks()->[(&'static str,&'static str,&'static str);6]{[
    ("nested","/records","/records"),("direct","/records","/records"),'''+places+']}\n'
    for f in ['count_failures','session_failures','check_corpus']:
        src += function('list/measurement',f)
    src += function('list/window_work','parenting_failure')
    src += function('list/row_recycle','compare_requests')
    for part in ['cadence','paging','metrics']:
        src+=Path('oracle/'+part+'.rs').read_text()
    return src+'fn main(){cadence();paging();metrics();recycle();}\n'

def bootstrap(rust,work,run):
    lib=Path(os.environ['CARGO_TARGET_DIR'])/'debug'
    dep=next(lib.rglob('libserde_json-*.rlib'))
    dirs=sorted(set(p.parent for p in lib.rglob('*.rlib')))
    (work/'observations.rs').write_text(helpers(rust))
    run(['rustc','--edition=2021','observations.rs','--extern',f'serde_json={dep}',
         *[f'-Ldependency={p}' for p in dirs]])
    return run(['./observations'])
