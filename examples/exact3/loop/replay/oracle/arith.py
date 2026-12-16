"""Keep the exact pre-arithmetic graph for unchanged files' stamps.
Replace the two changed samples, and run all fixed probes on today's link.
"""
import csv, hashlib, json, os, shutil, subprocess, sys, tempfile
from pathlib import Path
from types import SimpleNamespace
import changes, stage

changed={'simulate.lsrk':30,'projection.lsrk':8}
scripts=['wasm','probes','regressions','changes/arith','changes/arith_project']

def history(c):
    with tempfile.TemporaryDirectory() as d:
        root=Path(d)/'replay'
        root.mkdir()
        for name in ['types.lsrk','shared','schedule']:
            (root.parent/name).symlink_to((c.root.parent/name).resolve())
        for name in changes.base+changes.added+['oracle','vendor','order','mutation-survivors.tsv']:
            path=c.root/name
            if name in changed:
                path=c.root/'oracle/history/arith'/(path.stem+'.in')
            (root/name).symlink_to(path)
        os.chdir(root)
        try:
            old=SimpleNamespace(root=root,stage=c.stage,laser=c.laser,run=c.run,vectors=c.vectors)
            named,report=changes.prior(old)
            additional=changes.verify(old)
        finally:
            os.chdir(c.root)
    # The previous sim/projection samples are retained as history only.
    report['sampled']-=45
    for category in ['refused_after_probe','equivalent']:
        report[category]=[r for r in report[category] if r[0] not in changed]
    report['refused_initially']=report['sampled']-len(report['refused_after_probe'])-len(report['equivalent'])
    return named,report,additional

def probe(binary,kind):
    names=scripts
    if kind=='simulate.lsrk':names=['wasm','changes/arith']
    if kind=='projection.lsrk':names=['wasm','probes','regressions','changes/arith_project']
    script='\n'.join(Path('oracle/'+s+'.js').read_text() for s in names)
    subprocess.run(['node','-',binary,'oracle/vectors.jsonl','oracle/examples.jsonl'],
                   input=script,text=True,check=True,timeout=60)

def run(c):
    named,report,additional=history(c)
    probe(c.stage/'replay.wasm','all')
    inputs=[*changes.base,'oracle/arith.py','oracle/changes.py','oracle/initial.order','oracle/stage.py',
            'oracle/faults.py','oracle/examples.jsonl','oracle/vectors.jsonl',
            *['oracle/'+s+'.js' for s in scripts],*sorted(Path('vendor/base').glob('*.lsrk'))]
    hashes={str(f):hashlib.sha256(Path(f).read_bytes()).hexdigest() for f in inputs+changes.shared}
    stamp=dict(compiler=c.run([c.laser,'--version']).strip(),inputs=hashes)
    dest=Path('oracle/changes').resolve()
    with tempfile.TemporaryDirectory() as d:
        for f in inputs:
            p=Path(d)/f
            p.parent.mkdir(exist_ok=True,parents=True)
            shutil.copy(f,p)
        shutil.copy('oracle/initial.order',Path(d)/'order')
        for name,n in changed.items():
            out=dest/(Path(name).stem+'.tsv')
            key=out.with_suffix('.json')
            if not out.exists() or not key.exists() or json.loads(key.read_text())!=stamp:
                cmd='. "$LANE_ROOT/lane-env.sh"; python3 -B oracle/arith.py '
                r=subprocess.run(['kmutate',name,'--root','.', '--fast',cmd+name,'--run',cmd+'all',
                                  '--jobs','1','--max',str(n),'--timeout','300','--out',out],
                                 cwd=d,env=dict(os.environ,REPLAY_LOOP=str(Path('..').resolve())))
                assert r.returncode in (0,1) and out.exists()
                key.write_text(json.dumps(stamp,indent=2)+'\n')
            rows=list(csv.DictReader(out.open(),delimiter='\t'))
            assert len(rows)==n and all(r['result'] in ('refused','SURVIVED') for r in rows)
            missed=[[r[k] for k in ['file','line','was','became']] for r in rows if r['result']=='SURVIVED']
            additional[name]=dict(sampled=n,refused=n-len(missed),equivalent=missed)
        import faults
        cache=dest/'named.json'
        if not cache.exists() or json.loads(cache.read_text()).get('stamp')!=stamp:
            faults.edits['start']=('lo_replay_plus(left: now,right:', 'lo_replay_plus(left: 0,right:')
            faults.edits={k:v for k,v in faults.edits.items() if k not in ('required','both')}
            # Only the simulator and resolve are required for this control.
            stage.assemble(Path(d),changes.base)
            refused=faults.named(c.run,c.laser,Path(d),c.vectors)
            cache.write_text(json.dumps(dict(stamp=stamp,refused=refused),indent=2)+'\n')
        assert json.loads(cache.read_text())['refused']==named[2:]
    missed=[r for name in changed for r in additional[name]['equivalent']]
    reasons=list(csv.DictReader(open('oracle/changes/arithmetic.tsv'),delimiter='\t'))
    assert sorted(missed)==sorted([r[k] for k in ['file','line','was','became']] for r in reasons if r['reason']),missed
    return named,report,additional

if __name__=='__main__':
    if len(sys.argv)>1:
        stage.assemble(Path('.'),changes.base)
        subprocess.run([os.environ['LASER'],'build','replay.lsrk','--dev','--lean','--target=wasm32','-o','sample.wasm'],check=True)
        probe('sample.wasm',sys.argv[1])
    else:
        import check as c
        c.stage=c.work/'dev'
        print(run(c)[2])
