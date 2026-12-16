"""Portable check, Rust oracle and integration in a separate workspace."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess
import sys
import tempfile

from render import replay
from replay_result import complete
from workspace import target, tree, prepare, private

root = Path.cwd()
laser = os.environ['LASER']
mode = sys.argv[1] if len(sys.argv) > 1 else 'all'
report = dict(host=platform.platform(), rust_pin=os.environ['EXACT3_PIN'],
              compiler_pin=os.environ['K_PIN'], rustc=subprocess.check_output(
                  ['rustc','--version'],text=True).strip())
phase = 'rung1'
dest = target / 'launch'
dest.mkdir(exist_ok=True)
frozen = Path('oracle/vectors.jsonl')


def clean(s):
    return (s.replace(laser,'$LASER').replace(str(dest),'$BUILD')
            .replace(str(tree),'$REFERENCE').replace(str(target),'$CARGO_TARGET_DIR')
            .replace(os.environ['TMPDIR'],'$TEMP').replace(str(root),'$LAUNCH'))


def run(*args, cwd=root, allow=False):
    command = clean(shlex.join(list(map(str,args))))
    report.setdefault(phase,{}).setdefault('commands',[]).append(command)
    p = subprocess.run(args,cwd=cwd,capture_output=True,text=True)
    if p.returncode and not allow:
        print((p.stdout+p.stderr)[-3000:],file=sys.stderr)
        raise RuntimeError(command)
    return p


def stage():
    imports = {}
    chunks = []
    for name in Path('sources.order').read_text().splitlines():
        f = Path(name)
        if name.startswith('vendor/base/'):
            if mode != 'replay':
                snap = sorted(Path('../../base/snapshot').glob('[0-9][0-9][0-9]'))[-1]
                assert f.read_bytes() == (snap/f.name).read_bytes()
                report.setdefault('base',{})[f.name] = snap.name
            shutil.copyfile(f,dest/f.name)
            continue
        for line in f.read_text().splitlines():
            m = re.fullmatch(r'from "([^"]+)" import (.+)', line)
            if not m:
                chunks.append(line)
                continue
            dep = Path(m[1])
            if dep.is_file():
                shutil.copyfile(dep,dest/dep.name)
            imports.setdefault(dep.name,{}).update(dict.fromkeys(m[2].split(', ')))
        chunks.append('')
    head = [f'from "{name}" import {", ".join(keys)}' for name,keys in imports.items()]
    return '\n'.join(head+chunks)


def test(source, tests, mutant=False):
    path = dest/'suite.lsrk'
    path.write_text(source+'\n'+tests)
    p = run(laser,'test',path,'--json',allow=mutant)
    stats = complete(json.loads(p.stdout),path)
    assert set(stats['arms']) == {'pilot','native-o3','native-asan-ubsan'}
    if mutant:
        assert p.returncode==1 and stats['failed']>0
    else:
        assert stats['ok'] and stats['passed']==tests.count('pub fn test_')
    return stats


def build(source):
    impl = dest/'session.lsrk'
    impl.write_text(source)
    for arch in ('native64','wasm32'):
        v = json.loads(run(laser,'verify',impl,'--lean','--target='+arch,'--json').stdout)
        assert v['ok'] and v['lean_certify_ok']
        a = v['lean_approved_sites']
        report[phase][arch] = dict(approved=a,residual=v['lean_total_sites']-a)
    run(laser,'build',impl,'--lean','--release','--emit-abi',dest,'--static-lib',dest/'libsession.a')
    run(laser,'build',impl,'--lean','--release','--target=wasm32','-o',dest/'session.wasm')
    assert report['compiler_pin'][:12] in (dest/'session.rs').read_text().splitlines()[0]
    print('Verified and built',report[phase]['native64'],report[phase]['wasm32'],flush=True)


def main():
    global phase
    source = stage()
    if mode=='replay':
        test(source,replay())
        return
    build(source)
    if mode=='bench':
        from timing import bench
        phase='bench'
        report[phase]={}
        report[phase].update(bench(run,dest))
        Path('bench.json').write_text(json.dumps(report,indent=2)+'\n')
        return
    phase='rung2'
    if mode not in ('k-only','slice'):
        prepare()
        actual = run('cargo','run','--offline','--locked','--quiet','-p','exact-session',
                     '--example','launch_reference',cwd=tree).stdout
        actual += private(run,dest)
        assert actual == frozen.read_text(), 'stock outputs differ from vectors'
        (tree/'session/examples/launch_reference.rs').unlink()
    tests = replay()
    stats = test(source, tests)
    run(laser,'build',dest/'suite.lsrk','--lean','--release','--target=wasm32','-o',dest/'suite.wasm')
    n = int(run('node','oracle/wasm.js',dest/'suite.wasm').stdout)
    assert n==stats['passed']
    report[phase].update(passed=n,arms=stats['arms'],wasm=n,vectors=len(frozen.read_text().splitlines()),
                         sha256=hashlib.sha256(frozen.read_bytes()).hexdigest())
    print(n,'passed on all four builds',flush=True)
    if mode=='k-only':
        print(json.dumps(report,indent=2))
        return
    if mode=='slice':
        report[phase]['capture']='oracle/reference.rs linked with stock exact-session and oracle/private.rs on the pinned private bodies. Full check regenerates with Cargo.'
        Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
        return
    refused=[]
    for pair in Path('oracle/seeds.tsv').read_text().splitlines():
        old,new=pair.split('\t')
        assert old in source
        test(source.replace(old,new,1),tests,True)
        refused.append(pair)
        print('Rejected',old,flush=True)
    report[phase]['rejected']=refused
    Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')


with tempfile.TemporaryDirectory(dir=target.parent,prefix='') as short:
    os.environ['TMPDIR']=short
    main()
