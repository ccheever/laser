"""Run the long publication matrix alongside bounded groups of integration tests."""
import json,os,re,subprocess,sys
from pathlib import Path

def targets(tree,work):
    manifest=tree/'Cargo.toml'
    cmd=['cargo','metadata','--locked','--offline','--no-deps','--format-version=1','--manifest-path',str(manifest)]
    project=json.loads(subprocess.check_output(cmd))
    package=next(p for p in project['packages'] if p['name']=='exact-static-web')
    names=[t['name'] for t in package['targets'] if 'test' in t['kind'] and t['test']]
    return sorted(names,key=lambda name:(name!='authored_data',name))

def release(output):
    target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
    for m in re.finditer(r'(?m)^ +Running tests/[^\n]+\.rs \(([^\n]+)\)$',output):
        path=Path(m[1]).resolve()
        if not path.is_relative_to(target) or 'exact-static-web' not in path.parts:continue
        if path.is_file() and os.access(path,os.X_OK):path.unlink()

def batches(tree,work):
    yield 'library','exact-static-web',['--lib']
    yield 'dependent','exact-web-routes-check',[]
    names=targets(tree,work)
    if 'mechanism_matrix' in names:
        names.remove('mechanism_matrix')
        yield 'matrix','exact-static-web',['--test','mechanism_matrix','--','--test-threads=1']
    for i in range(0,len(names),4):
        yield f'web{i:02d}','exact-static-web',[flag for name in names[i:i+4] for flag in ['--test',name]]
    yield 'doc','exact-static-web',['--doc']
