"""Test projections on the differential core, also build the full import graph."""
import os,sys,tempfile,subprocess,json
from pathlib import Path
import check as c
import runtime,sweep
name='project.lsrk'
out=Path('oracle/project.lsrk.tsv')

def source():
    return Path(name).read_text()

def tests():
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as temp:
        old=c.work
        try:
            c.work=Path(temp)
            test=c.stage()+'\n'+source()+'\n'+Path('oracle/project.in').read_text()
            (c.work/'projections.lsrk').write_text(test)
            data=json.loads(c.run([c.laser,'test','projections.lsrk','--json']))
            assert data['ok'] and data['passed']==2 and len(data['arms'])==3 and data['entry_errors']==0
            assert [r['status'] for r in data['entries']]==['complete']
            return {k:data[k] for k in ('passed','failed','arms','entry_errors')}
        finally: c.work=old

def build():
    old=c.work
    try:
        c.work=old/'full'
        body=runtime.stage()+'\n'+source()
        (c.work/'dispatch.lsrk').write_text(body)
        builds=c.build()
        (c.work/'project.js').write_text(Path('oracle/wasm.js').read_text()+'\n'+Path('oracle/project.js').read_text())
        count=int(c.run(['node','project.js','dispatch.wasm',c.vectors]))
        assert count==len(c.vectors.read_text().splitlines())
        return dict(builds=builds,wasm_vectors=count,command='node project.js dispatch.wasm oracle/vectors.jsonl')
    finally: c.work=old

def inputs():
    return dict(core=sweep.fingerprint(),projection=sweep.digest(Path(name)),
                tests=sweep.digest(Path('oracle/project.in')),script=sweep.digest(Path(__file__)))

def audit():
    info=inputs()
    command='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/project.py test'
    env=dict(os.environ,LO_PARENT=str(c.root.parent))
    result=subprocess.run(['kmutate',name,'--root','.','--max','6','--jobs','1','--run',command,'--out',str(out)],env=env)
    assert result.returncode in (0,1) and info==inputs()
    rows=out.read_text()
    data=dict(inputs=info,sha256=sweep.digest(out),refused=rows.count('\trefused\t'),survived=rows.count('\tSURVIVED\t'))
    Path('oracle/project.json').write_text(json.dumps(data,indent=2)+'\n')

def verify():
    data=json.loads(Path('oracle/project.json').read_text())
    assert data.pop('inputs')==inputs() and data['sha256']==sweep.digest(out)
    return data

if __name__=='__main__':
    if c.mode=='test': print(tests())
    elif c.mode=='audit': audit()
    else: print(build())
