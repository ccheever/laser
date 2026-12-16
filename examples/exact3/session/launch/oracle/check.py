"""Portable check, Rust oracle and integration in a separate workspace."""
import hashlib
import json
import os
from pathlib import Path
import platform
import time
import tempfile
import shlex
import shutil
import subprocess
import sys

from render import replay
from replay_result import complete
from workspace import target, work, tree, prepare, private, generated

root = Path.cwd()
laser = os.environ['LASER']
mode = sys.argv[1] if len(sys.argv) > 1 else 'all'
report = dict(host=platform.platform(), rust_pin=os.environ['EXACT3_PIN'],
              compiler_pin=os.environ['K_PIN'], rustc=subprocess.check_output(
                  ['rustc','--version'],text=True).strip())
start=time.monotonic()
phase = 'rung1'
dest = work / 'build'
dest.mkdir(exist_ok=True)
frozen = Path('oracle/vectors.jsonl')


def clean(s):
    return (s.replace(laser,'$LASER').replace(str(dest),'$BUILD')
            .replace(str(tree),'$REFERENCE').replace(str(target),'$CARGO_TARGET_DIR')
            .replace(os.environ['TMPDIR'],'$TEMP').replace(str(root),'$LAUNCH'))


def run(*args, cwd=root, allow=False):
    command = clean(shlex.join(list(map(str,args))))
    report.setdefault(phase,{}).setdefault('commands',[]).append(command)
    before=time.monotonic()
    p = subprocess.run(args,cwd=cwd,capture_output=True,text=True)
    report[phase].setdefault('runs',[]).append(dict(exit=p.returncode,seconds=round(time.monotonic()-before,3)))
    if p.returncode and not allow:
        print((p.stdout+p.stderr)[-3000:],file=sys.stderr)
        raise RuntimeError(command)
    return p


def stage():
    from build_source import assemble
    return assemble(dest,report.setdefault('base',{}))


def test(source, tests):
    path = dest/'suite.lsrk'
    path.write_text(source+'\n'+tests)
    p = run(laser,'test',path,'--json',allow=True)
    if not p.stdout.strip():
        raise RuntimeError(p.stderr[-3000:])
    stats = complete(json.loads(p.stdout),path)
    assert set(stats['arms']) == {'pilot','native-o3','native-asan-ubsan'}
    failed = [t['name'] for t in stats['entries'][0]['tests'] if t['status']=='failed']
    if p.returncode or failed or not stats['ok']:
        raise SystemExit(f"Laser test exit {p.returncode}, failed cases {failed}")
    assert stats['passed']==tests.count('pub fn test_')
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
        save('combined.json')
        return
    source = stage()
    if mode=='replay':
        test(source,replay())
        return
    build(source)
    if mode=='origin-control':
        from adapter.install import install
        from integrate import guard, configure, browser
        from route import carrier_controls
        prepare()
        phase='origin_control'
        report[phase]=dict(guarded=guard(dest),tools=configure(dest),browser=browser(tree))
        report[phase]['stock']=carrier_controls(run)
        install(tree,dest)
        report[phase]['linked']=carrier_controls(run)
        assert report[phase]['stock']==report[phase]['linked']
        save('origin-control.json')
        print('Carrier controls',report[phase]['linked']['observations'],flush=True)
        return
    if mode=='bench':
        from timing import bench
        phase='bench'
        report[phase]={}
        report[phase].update(bench(run,dest))
        save('bench.json')
        return
    phase='rung2'
    portable(source)
    if mode in ('all','rung2'):
        print('Preparing pinned workspace and observing Rust',flush=True)
        prepare()
        assert oracle() == frozen.read_text(), 'stock outputs differ from vectors'
        report[phase]['generated']=generated(run,dest)
        print('Generated comparisons',report[phase]['generated'],flush=True)
    if mode=='k-only':
        print(json.dumps(report,indent=2))
        return
    seeds(source)
    print('Rung 2 verified in',round(time.monotonic()-start,2),'seconds',flush=True)
    if mode=='rung2':
        save('rung2.json')
        return
    from integrate import integration, compare
    from adapter.install import install
    phase='stock'
    report[phase]={}
    report[phase]['ok']=integration(run,clean,dest,report[phase])
    from gates import control,gates,suite_gate,digest_gate
    from tail import diagnostic
    answers=control(run)
    report[phase]['origin_tail']=diagnostic(run)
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
    report['integration_passed']=report['stock']['ok'] and report['rung3']['ok']
    print('Stock parity',report['parity'],'integration passed',report['integration_passed'],flush=True)
    if not report['parity']:
        save()
        raise SystemExit('Stock and linked results diverged or a command did not run')
    from parity import refusals
    report['parity_controls']=refusals(compare,report['stock'],report['rung3'])
    phase='controls'
    report[phase]={}
    report[phase]['private_digest']=digest_gate(run,dest)
    report[phase]['private_suite']=suite_gate(run)
    report[phase].update(gates(run,answers))
    assert report['controls']['private_suite']['refused']
    assert report['controls']['entries']==report['controls']['refused']>0
    save()
    print('Differential check passed in',report['elapsed_seconds'],'seconds',flush=True)


def oracle():
    outputs=[]
    for stem in ('reference','scene','edges'):
        example='launch_'+stem
        shutil.copyfile('oracle/'+stem+'.rs',tree/('session/examples/'+example+'.rs'))
        outputs.append(run('cargo','run','--offline','--locked','--quiet','-p','exact-session',
                           '--example',example,cwd=tree).stdout)
        (tree/('session/examples/'+example+'.rs')).unlink()
    return ''.join(outputs[:2])+private(run,dest)+outputs[2]


def save(filename='evidence.json'):
    report['elapsed_seconds']=round(time.monotonic()-start,3)
    destfile=Path(os.environ.get('LAUNCH_EVIDENCE',filename))
    with tempfile.NamedTemporaryFile(dir=destfile.parent,mode='w',delete=False) as f:
        f.write(json.dumps(report,indent=2)+'\n')
    os.replace(f.name,destfile)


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
    from faults import rejected
    report['rung2']['rejected']=rejected(run,laser,dest,source,replay())
    from audit import sweeps
    report["rung2"]["sweeps"]=sweeps()


if __name__=='__main__':
    if mode not in ('all','k-only','replay','bench','joined','rung2','origin-control'):
        raise SystemExit('use ./check.sh [all|k-only|replay|bench|joined|rung2|origin-control]')
    main()
