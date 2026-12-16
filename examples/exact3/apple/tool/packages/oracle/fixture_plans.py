"""Compare the same fixture plans before and after the runtime substitutions."""
import hashlib
import os
import re
import shutil
from pathlib import Path

def install(i):
    src=(i.reference/'apple/tool/tests/native_views.rs').read_text()
    block=src[src.index('fn standalone_native_view_'):src.index('fn run_native_panel(')]
    # Extract the five setup bodies in a separate module. The unmodified
    # integration test target keeps its own ignored tests and simulator runner.
    block=block[:block.rindex('}')+1]
    block=re.sub(r'(?m)^#\[.*\]\n','',block)
    for name in ['NativeViewClip','NativeViewSize']:
        block=block.replace('include_str!("appearance/'+name+'.swift")',
            'include_str!(concat!(env!("CARGO_MANIFEST_DIR"),"/tests/appearance/'+name+'.swift"))')
    calls=[k+'().unwrap();' for k in re.findall(r'(?m)^fn (\w+)\(',block) if k!='map_overlay']
    assert len(calls)==5
    code=Path('oracle/fixture_plans.rs').read_text().replace('LEGACY_INPUTS',block).replace('LEGACY_CALLS','\n    '.join(calls))
    (i.src/'fixture_plans.rs').write_text(code)
    i.append(i.src.with_suffix('.rs'),'#[cfg(test)] mod fixture_plans;')
    os.environ['AT_PLAN_INPUTS']=str(i.work/'plans')

def begin(i):
    path=i.work/'plans'
    if path.exists(): shutil.rmtree(path)
    path.mkdir()
    os.environ['AT_PLAN_REFERENCE']='1'

def verify(i):
    path=i.work/'plans'
    names={'panel','map','plain-map','clip','size','shop'}
    names.update(f'{host}-{app}' for host in ['macos','ios'] for app in ['panels','document','protocol'])
    assert names=={f.name for f in path.iterdir() if not f.suffix}
    result={}
    for name in sorted(names):
        data=(path/name).read_bytes()
        assert data and data==(path/(name+'.linked')).read_bytes(),name
        result[name]=hashlib.sha256(data).hexdigest()
    return result
