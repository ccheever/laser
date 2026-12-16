"""Per-source sweeps. Isolate each new fragment from other owners."""
import json,os,sys,subprocess,tempfile
from pathlib import Path
import check as c
from sweep import digest

def sources(name):
    if name=='record':
        return ['tier','deadlines','commands','subset','project','record']
    if name=='allowance':
        return ['tier','deadlines','commands','subset','allowance']
    if name=='selection':
        return ['tier','closure','deadlines','commands','subset','project','selection']
    raise AssertionError(name)

def stage(name):
    c.stage()
    imports={}
    body=[]
    for k in sources(name):
        for line in Path(k+'.lsrk').read_text().splitlines():
            if line.startswith('from "'):
                file,names=line.split(' import ')
                imports.setdefault(file,{}).update(dict.fromkeys(names.split(', ')))
            else: body.append(line)
    if name=='selection':
        import shutil
        shutil.copy(Path(os.environ.get('LO_PARENT','..'))/'schedule/admission.lsrk',c.work/'schedule.lsrk')
    source=''.join(k+' import '+', '.join(names)+'\n' for k,names in imports.items())+'\n'.join(body)+'\n'
    (c.work/'dispatch.lsrk').write_text(source)
    return source

def fingerprint(name):
    inputs=[Path(k+'.lsrk') for k in sources(name)]
    inputs+=[Path('oracle')/k for k in ('wasm.js',name+'.js',name+'.in','steer_audit.py')]
    inputs+=list(Path('vendor/base').glob('*.lsrk'))+[Path('../types.lsrk'),Path('../shared/unit_catalog.lsrk')]
    if name=='selection': inputs.append(Path('../schedule/admission.lsrk'))
    return dict(files={str(p):digest(p) for p in inputs},compiler=c.run([c.laser,'--version']).strip())

def probe(name,fast):
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as temp:
        c.work=Path(temp)
        source=stage(name)
        if fast:
            (c.work/'fast.js').write_text(Path('oracle/wasm.js').read_text().split('function replay(')[0]+Path('oracle/'+name+'.js').read_text())
            c.run([c.laser,'build','dispatch.lsrk','--release','--lean','--target=wasm32','-o','dispatch.wasm','--json'])
            c.run(['node','fast.js','dispatch.wasm'])
        else:
            (c.work/'slow.lsrk').write_text(source+Path('oracle/'+name+'.in').read_text())
            r=json.loads(c.run([c.laser,'test','slow.lsrk','--json']))
            assert r['ok'] and not r['entry_errors'] and r['passed'] and [x['status'] for x in r['entries']]==['complete']

def verify(name):
    data=json.loads(Path('oracle/'+name+'.audit.json').read_text())
    assert data.pop('fingerprint')==fingerprint(name) and digest(Path('oracle/'+name+'.tsv'))==data['sha256']
    return data

def audit(name):
    info=fingerprint(name)
    env=dict(os.environ,LO_PARENT=str(c.root.parent))
    command='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/steer_audit.py '+name
    out=Path('oracle/'+name+'.tsv')
    p=subprocess.run(['kmutate',name+'.lsrk','--root','.','--max','8','--jobs','1',
                      '--fast',command+' fast','--run',command+' slow','--out',str(out)],env=env)
    assert p.returncode in (0,1) and info==fingerprint(name)
    rows=out.read_text()
    data=dict(fingerprint=info,sha256=digest(out),refused=rows.count('\trefused\t'),survived=rows.count('\tSURVIVED\t'))
    assert data['refused']+data['survived']==len(rows.splitlines())-1>0
    Path('oracle/'+name+'.audit.json').write_text(json.dumps(data,indent=2)+'\n')

if __name__=='__main__':
    if len(sys.argv)==3: probe(sys.argv[1],sys.argv[2]=='fast')
    else: audit(sys.argv[1])
