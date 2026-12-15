"""Bound the disk footprint of the unmodified web integration tests."""
import json,os,subprocess
from pathlib import Path


def targets(tree):
    meta=json.loads(subprocess.check_output(['cargo','metadata','--no-deps','--offline','--locked','--format-version','1'],cwd=tree))
    web=next(p for p in meta['packages'] if p['name']=='exact-static-web')
    return [x['name'] for x in web['targets'] if 'test' in x['kind']]


def discard(tests):
    root=Path(os.environ['CARGO_TARGET_DIR'])/'debug/build/exact-static-web'
    names={name.replace('-','_') for name in tests}
    for p in root.glob('*/out/*'):
        if p.name.split('-')[0] in names and p.is_file() and os.access(p,os.X_OK) and p.stat().st_size>1000000:
            p.unlink()


def batches(tree):
    tests=targets(tree)
    yield 'unit',['-p','exact-static-web','--lib'],[]
    for i in range(0,len(tests),4):
        batch=tests[i:i+4]
        args=sum((['--test',name] for name in batch),[])
        yield 'web'+str(i//4),['-p','exact-static-web']+args,batch
    yield 'docs',['-p','exact-static-web','--doc'],[]
    yield 'dependent',['-p','exact-web-routes-check'],[]
    yield "session",["-p","exact-session-web"],[]
    yield 'hourly',['-p','exact-static-web','--test','finite_values','--','--ignored'],['finite_values']
