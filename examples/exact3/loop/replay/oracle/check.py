"""Run unchanged tests against instrumented stock and a separate K overlay."""
from pathlib import Path
import json, os, platform, re, shutil, subprocess, sys

root = Path.cwd()
work = Path(os.environ['CARGO_TARGET_DIR']).resolve()/'hourly'
tree = Path(os.environ['RUST_TREE']).resolve()
laser = os.environ['LASER']
cargo = ['cargo','test','--offline','--locked','-p','exact-loop','--lib','--']
cases = ['hourly::schedule::checks::replay::','checks::tests::hourly_timings::']
vectors = Path('oracle/vectors.jsonl')
stage = work/'library'


def run(args, cwd=root, reject=False, **env):
    p = subprocess.run(args, cwd=cwd, env=dict(os.environ,**env), text=True,
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if bool(p.returncode)!=reject:
        print(p.stdout[-4000:])
        raise RuntimeError(f'{args} exited {p.returncode}')
    return p.stdout


def overlay(kind):
    dst = work/kind
    if dst.exists():
        shutil.rmtree(dst)
    shutil.copytree(tree,dst,symlinks=True,ignore=shutil.ignore_patterns('.git','target'),
                    copy_function=shutil.copy)
    run(['git','init','-q'],cwd=dst)
    run(['git','add','-N','-f','--all'],cwd=dst)
    return dst


def harvest():
    folder = overlay('capture')
    src = folder/'loop/src/hourly'
    hourly = src.with_suffix('.rs')
    hourly.write_text(hourly.read_text()+'\n'+Path('oracle/driver.rs').read_text())
    path = src/'timings.rs'
    path.write_text(path.read_text().replace('fn resolve<T>', 'fn original_resolve<T>')+
                    '\n'+Path('oracle/locations.rs').read_text())
    log = work/'calls'
    log.unlink(missing_ok=True)
    path = src/'replay.rs'
    path.write_text(path.read_text().replace('fn simulate(', 'fn original_simulate(')+
                    '\n'+Path('oracle/packet.rs').read_text()+Path('oracle/simulate.rs').read_text())
    args = cargo+cases+['oracle_presence','oracle_schedules','--test-threads=2']
    p = subprocess.run(args,cwd=folder,env=dict(os.environ,REPLAY_LOG=str(log),
                       CARGO_TARGET_DIR=str(work/'capture-target')),text=True,
                       stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (work/'capture.log').write_text(p.stdout)
    print(p.stdout[-1500:],flush=True)
    rows = sorted(set(log.read_text().splitlines()))
    data = ''.join(s+'\n' for s in rows)
    if 'capture' in sys.argv:
        (work/'fresh.jsonl').write_text(data)
    else:
        assert vectors.read_text()==data, 'oracle changed'
    return dict(command=' '.join(args), exit=p.returncode, vectors=len(rows),
                failures=sorted(re.findall(r'^test (\S+)(?: - should panic)? \.\.\. FAILED$',p.stdout,re.M)),
                passed=int(re.search(r'test result: \w+\. (\d+) passed',p.stdout)[1]))


def build():
    if stage.exists():
        shutil.rmtree(stage)
    stage.mkdir()
    from stage import assemble
    assemble(stage,Path('order').read_text().splitlines())
    result = {}
    for name, extra in [('native',['--emit-abi','abi','--static-lib','libreplay.a']),
                        ('wasm',['--target=wasm32','-o','replay.wasm'])]:
        args=['build','replay.lsrk','--release','--lean','--json']+extra
        data=json.loads(run([laser]+args,cwd=stage))
        assert data['ok'] and data['verification_mode']=='lean4'
        result[name]=dict(command='laser '+' '.join(args),approved=data['lean_approved'],
                          residual=data['lean_total']-data['lean_approved'])
    return result


def test(reject=False, supplemental=False):
    from vectors import load, generate
    import examples
    lines=list(examples.generate() if supplemental else generate(load(vectors)))
    path='examples.lsrk' if supplemental else 'cases.lsrk'
    (stage/path).write_text('\n'.join(lines)+'\n')
    args=['test',path,'--json','--pilot-fuel=3000000000','--native-timeout-ms','3600000']
    report=json.loads(run([laser]+args,cwd=stage,reject=reject))
    if reject:
        assert report['failed'] and not report['ok']
        return
    assert report['ok'] and len(report['arms'])==3 and report['passed']>0
    assert report['entry_errors']==0 and len(report['entries'])==1
    entry=report['entries'][0]
    assert entry['status']=='complete' and len(entry['tests'])==report['passed']
    assert all(t['status']=='passed' for t in entry['tests'])
    return dict(command='laser '+' '.join(args),passed=report['passed'],arms=report['arms'])


if __name__=='__main__':
    if 'capture' in sys.argv:
        status=harvest()
        print(status)
        sys.exit(status['exit'])
    if 'bench' in sys.argv:
        import bench
        build()
        bench.measure(stage,tree,run)
        sys.exit()
    import evidence,generated,examples,arith,join,integration,policy
    c=sys.modules[__name__]
    result=evidence.metadata(c)
    try:
        result['rung1']=build()
        import bench
        result['profiles']=bench.matrix(c)
        result['joined_subset']=join.compare(c)
        result['rung2']=test()
        result['rung2']['supplemental']=test(supplemental=True)
        r=result['rung2']
        r['mutations'],r['sweep'],r['additional']=arith.run(c)
        import guards
        guards.check(c,r['additional'])
        result['capture']=harvest()
        result['capture']['examples']=examples.harvest(c)
        result['generated']=generated.compare(c)
        folder=overlay('stock')
        stock,log=integration.run_cases(folder,work,'stock',cargo+cases+['--test-threads=2'])
        result['stock']=stock
        result['rung3']=integration.compare(folder,work,stage,cargo,cases,stock)
        result['policy']=policy.build(c)
        result['policy']['overlay']=policy.compare(c,folder)
        evidence.finish(c,result)
    finally:
        Path('evidence.json').write_text(json.dumps(result,indent=2)+'\n')
    print(result)
    sys.exit(int(not result['passed']))
