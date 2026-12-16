"""Additional control-flow probes for the local owner model."""
import json,os,subprocess,sys,tempfile
from pathlib import Path
import check as c
import runtime
from sweep import digest

def fingerprint():
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as temp:
        original=c.work
        c.work=Path(temp)
        runtime.stage()
        inputs={p.name:digest(p) for p in sorted(c.work.glob('*.lsrk'))}
        c.work=original
    for name in ('runtime.py','runtime_sweep.py','hourly.in','owner.in','replay.py'):
        inputs[name]=digest(Path('oracle')/name)
    return dict(compiler=c.run([c.laser,'--version']).strip(),inputs=inputs)

def verify():
    data=json.loads(Path('oracle/owner-audit.json').read_text())
    assert data['fingerprint']==fingerprint()
    assert set(data['sweeps'])==set(runtime.parts)
    for k,v in data['sweeps'].items():
        assert digest(Path('oracle')/(k+'.tsv'))==v['sha256']
    return data['sweeps']

def main():
    if sys.argv[1:]==['fast']:
        with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as temp:
            c.work=Path(temp)
            runtime.test(runtime.stage())
        return
    info=fingerprint()
    results={}
    env=dict(os.environ,LO_PARENT=str(c.root.parent))
    command='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/runtime_sweep.py fast'
    for name in runtime.parts:
        out=Path('oracle')/(name+'.tsv')
        p=subprocess.run(['kmutate',name,'--root','.','--run',command,'--max','4','--jobs','1','--out',str(out)],env=env)
        assert out.exists() and p.returncode in (0,1)
        rows=out.read_text()
        results[name]=dict(refused=rows.count('\trefused\t'),survived=rows.count('\tSURVIVED\t'),sha256=digest(out))
        print(name,results[name],flush=True)
    assert info==fingerprint()
    Path('oracle/owner-audit.json').write_text(json.dumps(dict(fingerprint=info,sweeps=results),indent=2)+'\n')

if __name__=='__main__': main()
