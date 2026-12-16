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
stage = work/'build'


def run(args, cwd=root, reject=False, **env):
    p = subprocess.run(args, cwd=cwd, env=dict(os.environ,**env), text=True,
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if bool(p.returncode)!=reject:
        print(p.stdout[-4000:])
        raise RuntimeError(f'{args} exited {p.returncode}')
    return p.stdout


def overlay(kind):
    dst = work/kind
    dst.mkdir(exist_ok=True)
    for p in tree.iterdir():
        if p.name not in ('.git','target','loop') and not (dst/p.name).is_symlink():
            (dst/p.name).symlink_to(p)
    if (dst/'loop').exists():
        shutil.rmtree(dst/'loop')
    shutil.copytree(tree/'loop',dst/'loop',symlinks=True)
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
    args = cargo+['timing_paths_replay_names_the_relocated_input_on_parse_errors']+['oracle_presence','--test-threads=2']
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
                passed=int(re.search(r'test result: \w+\. (\d+) passed',p.stdout)[1]))


def build():
    if stage.exists():
        shutil.rmtree(stage)
    stage.mkdir()
    shutil.copy('../types.lsrk',stage)
    (stage/'replay.lsrk').write_text('\n'.join(Path(p).read_text() for p in Path('order').read_text().splitlines()))
    result = {}
    for name, extra in [('native',['--emit-abi','abi','--static-lib','libreplay.a']),
                        ('wasm',['--target=wasm32','-o','replay.wasm'])]:
        args=['build','replay.lsrk','--release','--lean','--json']+extra
        data=json.loads(run([laser]+args,cwd=stage))
        assert data['ok'] and data['verification_mode']=='lean4'
        result[name]=dict(command='laser '+' '.join(args),approved=data['lean_approved'],
                          residual=data['lean_total']-data['lean_approved'])
    return result


def test(reject=False):
    lines=['from "replay.lsrk" import lo_replay_resolve']
    for i, line in enumerate(sorted({json.dumps(json.loads(s)[1]) for s in vectors.read_text().splitlines()})):
        name, flags, code = json.loads(line)
        assert name=='resolve'
        a,b,c=map(json.dumps,flags)
        lines += [f'pub fn test_lo_replay_{i}() -> bool:',
                  f'\treturn lo_replay_resolve(old: {a}, new: {b}, required: {c})=={code}']
    (stage/'cases.lsrk').write_text('\n'.join(lines)+'\n')
    args=['test','cases.lsrk','--json']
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
        print(harvest())
        sys.exit()
    if 'bench' in sys.argv:
        import bench
        build()
        bench.measure(stage,tree,run)
        sys.exit()
    pin=run(['git','rev-parse','HEAD'],cwd=tree).strip() if (tree/'.git').exists() else os.environ['EXACT3_PIN']
    result=dict(host=platform.platform(),exact3=pin,laser=run([laser,'--version']).strip(),
                rustc=run(['rustc','--version']).strip(),group='replay',passed=False)
    try:
        result['rung1']=build()
        result['rung2']=test()
        file=stage/'replay.lsrk'
        file.write_text(file.read_text().replace('if required:', 'if not required:'))
        test(True)
        result['rung2']['mutations']=1
        result['capture']=harvest()
        result['rung3']=dict(claimed=False,reason='No dependent')
        result['passed']=result['capture']['exit']==0
    finally:
        Path('evidence.json').write_text(json.dumps(result,indent=2)+'\n')
    print(result)
    sys.exit(int(not result['passed']))
