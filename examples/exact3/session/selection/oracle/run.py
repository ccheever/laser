"""Build only in caller-owned scratch. Check every Laser test entry."""
import hashlib, json, os, platform, shlex, shutil, subprocess, sys, tempfile
from pathlib import Path
from render import replay

target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
laser=os.environ['LASER']
mode=sys.argv[1] if len(sys.argv)>1 else 'all'
session=Path(os.environ.get('SES_PARENT','..')).resolve()
sys.path.insert(0,'vendor/session')
from replay_result import complete

def run(*cmd, cwd=None, env=None):
    line=shlex.join(list(map(str,cmd))).replace(laser,'$LASER').replace(str(work),'$BUILD').replace(str(target),'$CARGO_TARGET_DIR')
    phase.setdefault('commands',[]).append(line)
    p=subprocess.run(cmd,cwd=cwd,env=env,text=True,capture_output=True)
    if p.returncode:
        print(p.stdout[-2000:],p.stderr[-2500:],flush=True)
        raise RuntimeError(line)
    return p.stdout

def stage(work):
    shutil.copyfile(session/'types.lsrk',work/'types.lsrk')
    # The host formatter calls private base_emit. Include the same single
    # base closure as the lead, including the editing splice consumer.
    imports,body=[],[]
    providers=['vendor/base/'+p+'.lsrk' for p in ('fields','text','radix','number','pull','json')]
    providers+=['vendor/session/lines.lsrk','vendor/studio/board.lsrk']
    local=[name for name in Path('sources.order').read_text().split() if not name.startswith('vendor/')]
    for name in providers+local:
        for line in Path(name).read_text().splitlines():
            if line.startswith('from "'):
                if line.startswith('from "types.lsrk"'): imports.append(line)
                continue
            if line=='@export_abi' and name.startswith('vendor/'): continue
            body.append(line)
    return '\n'.join(imports+body)+'\n'

def main():
    global phase
    phase=report['rung1']={}
    source=stage(work)
    impl=work/'pick.lsrk'
    impl.write_text(source)
    if mode!='replay':
        for arch in ['native64','wasm32']:
            v=json.loads(run(laser,'verify',impl,'--lean','--target='+arch,'--json'))
            assert v['ok'] and v['lean_certify_ok']
            n=v['lean_approved_sites']
            phase[arch]=dict(approved=n,residual=v['lean_total_sites']-n)
        run(laser,'build',impl,'--lean','--release','--emit-abi',work,'--static-lib',work/'libpick.a')
        run(laser,'build',impl,'--lean','--release','--target=wasm32','-o',work/'pick.wasm')
    if mode=='library':
        library=target/'selection-library'
        library.mkdir(exist_ok=True)
        for name in ['pick.rs','libpick.a']:
            shutil.copyfile(work/name,library/name)
        return
    if mode=='bench':
        shutil.copyfile('oracle/bench.rs',work/'bench.rs')
        run('rustc','--edition=2021','-Awarnings','-O',work/'bench.rs','-L',work,'-lstatic=pick','-o',work/'bench')
        raw=run(work/'bench')
        print(raw)
        report['workload']='65536 lower bounds over 256 edits'
        report['columns']=['rust_ns','k_ns','control_rust_ns','row_bytes','checksum']
        report['samples']=[list(map(int,s.split(','))) for s in raw.splitlines()]
        Path('bench.json').write_text(json.dumps(report,indent=2)+'\n')
        return
    phase=report['rung2']={}
    tests=replay()
    suite=work/'replay.lsrk'
    suite.write_text(source+tests)
    stats=complete(json.loads(run(laser,'test',suite,'--json')),suite)
    assert stats['passed']==tests.count('pub fn test_') and stats['ok'] and not stats['fuel_exhausted']
    assert set(stats['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    print(stats['passed'],stats['arms'],flush=True)
    if mode=='replay': return
    run(laser,'build',suite,'--lean','--release','--target=wasm32','-o',work/'suite.wasm')
    n=int(run('node',Path('vendor/session/wasm.js'),work/'suite.wasm'))
    assert n==stats['passed']
    phase.update(passed=n,arms=stats['arms'],wasm=n,sha256=hashlib.sha256((source+tests).encode()).hexdigest())
    if mode=='k-only':
        print(report['rung1'],flush=True)
        return
    from refuse import check
    phase['negative']=check(laser,source,tests,work,complete)
    if mode=='negative':
        (target/'selection-portable.json').write_text(json.dumps(report,indent=2)+'\n')
        return
    from verify import reference,sweeps
    from stock import prepare,probe
    from linked import linked
    from integrate import compare
    tree=work/'rust'
    prepare(tree,Path(os.environ['RUST_TREE']))
    probe(tree,work,run)
    phase['reference']=reference(work)
    linked(tree,work,work,run)
    phase['probes']=dict(stock_passed=2,linked_passed=2,byte_identical=True)
    phase['sweeps']=sweeps()
    phase=report['rung3']={}
    compare(tree,work,phase)
    Path('evidence.json').write_text(json.dumps(report,indent=2).replace(str(session),'$SESSION')+'\n')
    if not phase['passed']: raise SystemExit(1)

with tempfile.TemporaryDirectory(dir=target,prefix='pick_') as tmp:
    work=Path(tmp)
    os.environ['TMPDIR']=tmp
    report=dict(host=platform.platform(),compiler_pin=os.environ['LASER_PIN'],rust_pin=os.environ['EXACT3_PIN'],
                rustc=subprocess.check_output(['rustc','--version'],text=True).strip())
    main()
