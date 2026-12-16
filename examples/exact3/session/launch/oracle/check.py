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

from render import replay
from replay_result import complete
from workspace import target, tree, prepare, private, generated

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
                print(f.name,'matches base',snap.name,flush=True)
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
    if mode=='joined':
        from join import joined
        phase='joined'
        report[phase]={}
        report[phase].update(joined(run,target,laser))
        Path('combined.json').write_text(json.dumps(report,indent=2)+'\n')
        return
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
    if mode=='all':
        prepare()
        assert oracle() == frozen.read_text(), 'stock outputs differ from vectors'
        report[phase]['generated']=generated(run,dest)
    portable(source)
    if mode=='k-only':
        print(json.dumps(report,indent=2))
        return
    seeds(source)
    from integrate import integration, compare
    from adapter.install import install
    phase='stock'
    report[phase]={}
    report[phase]['ok']=integration(run,clean,dest,report[phase])
    save()
    from gates import control,gates,suite_gate
    from tail import diagnostic
    answers=control(run)
    report[phase]['origin_tail']=diagnostic(run)
    save()
    install(tree,dest)
    phase='rung3'
    report[phase]={}
    report[phase]['matches']=oracle()==frozen.read_text()
    report[phase]['ok']=integration(run,clean,dest,report[phase]) and report[phase]['matches']
    report[phase]['origin_tail']=diagnostic(run)
    observed=dict(stock=report['stock']['origin_tail'],linked=report[phase]['origin_tail'])
    report[phase]['tail_matches']=(observed['stock']==observed['linked'] and
                                   observed==json.loads(Path('oracle/tail.json').read_text()))
    report['parity']=report[phase]['tail_matches'] and compare(report['stock'],report[phase]) and report[phase]['matches']
    save()
    phase='controls'
    report[phase]={}
    report[phase]['private_suite']=suite_gate(run)
    report[phase].update(gates(run,answers))
    save()
    if not (report['parity'] and report['stock']['ok'] and report['rung3']['ok']):
        raise SystemExit(1)


def oracle():
    outputs=[]
    for stem in ('reference','scene'):
        example='launch_'+stem
        shutil.copyfile('oracle/'+stem+'.rs',tree/('session/examples/'+example+'.rs'))
        outputs.append(run('cargo','run','--offline','--locked','--quiet','-p','exact-session',
                           '--example',example,cwd=tree).stdout)
        (tree/('session/examples/'+example+'.rs')).unlink()
    return ''.join(outputs)+private(run,dest)


def save():
    Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')


def portable(source):
    tests = replay()
    stats = test(source, tests)
    run(laser,'build',dest/'suite.lsrk','--lean','--release','--target=wasm32','-o',dest/'suite.wasm')
    n = int(run('node','oracle/wasm.js',dest/'suite.wasm').stdout)
    assert n==stats['passed']
    report[phase].update(passed=n,arms=stats['arms'],wasm=n,vectors=len(frozen.read_text().splitlines()),
                         sha256=hashlib.sha256(frozen.read_bytes()).hexdigest())
    print(n,'passed on all four builds',flush=True)


def seeds(source):
    from probe import probes
    from workspace import queue, native_cases, overflow
    report['rung2'].update(native_cases(run,dest))
    report['rung2']['overflow']=overflow(run,dest)
    report['rung2']['queue']=queue(run,dest)
    report['rung2']['binding_skips']=probes(run,dest)
    mutations(source)
    from audit import sweeps
    report["rung2"]["sweeps"]=sweeps()


def mutations(source):
    rejected=[]
    tests=replay()
    for pair in Path('oracle/seeds.tsv').read_text().splitlines():
        old,new=pair.split('\t')
        assert old in source,old
        # Isolate the targeted operation. The full unmodified suite ran above.
        if old in Path('identity.lsrk').read_text():
            stem='digest_'
        elif 'seq!=' in old or 'if next==' in old:
            stem='connection'
        elif 'sent:' in old:
            stem='closing'
        elif old in Path('walk.lsrk').read_text():
            stem='walk'
        elif old in Path('streams.lsrk').read_text():
            stem='streams'
        elif old in Path('queue.lsrk').read_text():
            stem='queue'
        elif old in Path('resolved.lsrk').read_text():
            stem='scene_'
        elif 'saved.' in old or 'action=3' in old:
            stem='suite'
        elif 'plan.tag' in old or 'begun.' in old or 'q.op' in old:
            stem='invalid_plan'
        else:
            stem='end_'
        parts=re.split(r'(?=^(?:pub )?fn )',tests,flags=re.M)
        subset=''.join(t for t in parts if not t.startswith('pub fn test_') or
                       t.startswith('pub fn test_ses_launch_'+stem))
        assert 'pub fn test_' in subset
        stats=test(source.replace(old,new,1),subset,True)
        rejected.append(dict(change=pair,failed=stats['failed']))
        print('Rejected',old,flush=True)
    report['rung2']['rejected']=rejected



if __name__=='__main__':
    if mode not in ('all','k-only','replay','bench','joined'):
        raise SystemExit('use ./check.sh [k-only|replay|bench|joined]')
    # The full private bind name includes the pid and subsecond suffix.
    base=target.parent
    if 'LANE_ROOT' in os.environ:
        base=Path(os.environ['LANE_ROOT'])/'scratch'
    short=base/'lc'
    short.mkdir(exist_ok=True)
    os.environ['TMPDIR']=str(short)
    main()
