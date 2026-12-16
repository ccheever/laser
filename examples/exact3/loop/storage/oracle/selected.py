"""Per-source kmutate records. A fast rejection runs no Cargo or generator."""
import csv, hashlib, json, os, subprocess, tempfile
from pathlib import Path
import piece,logprobe

def digest(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def audit(key):
    file=key+'.lsrk'
    dest=Path('oracle',key+'-faults.json')
    extra=key in logprobe.parts
    paths=[Path(p) for p in (logprobe.parts if extra else piece.parts)[key]]+[Path('oracle',key+'_test.lsrk'),Path('oracle/piece.py'),Path('oracle/probe.cjs')]
    if extra: paths.append(Path('oracle/logprobe.py'))
    if key=='routing': paths.append(Path('../types.lsrk'))
    inputs={str(p):digest(p) for p in paths}
    inputs['compiler']=subprocess.check_output([os.environ['LASER'],'--version'],text=True).strip()
    fast='python3 -B oracle/'+('logprobe' if extra else 'piece')+'.py '+key
    cmd=['kmutate',file,'--root','.', '--max','40','--jobs','2','--seed','147',
         '--fast',fast,'--run',fast+' all','--out','RESULT.tsv']
    if dest.exists():
        d=json.loads(dest.read_text())
        if d['inputs']==inputs and d['command']==cmd: return d
    env=dict(os.environ,LO_STORAGE_TYPES=str(Path('../types.lsrk').resolve()))
    with tempfile.TemporaryDirectory() as tmp:
        path=Path(tmp)/'results.tsv'
        r=subprocess.run(cmd[:-1]+[str(path)],env=env)
        assert r.returncode in (0,1) and path.exists()
        rows=list(csv.DictReader(path.open(),delimiter='\t'))
        assert 0<len(rows)<=40 and all(f['result'] in ('refused','SURVIVED') for f in rows)
        assert all(inputs[str(p)]==digest(p) for p in paths)
        d=dict(inputs=inputs,command=cmd,rows=rows)
        dest.write_text(json.dumps(d,indent=2)+'\n')
        return d

if __name__=='__main__':
    import sys
    for key in sys.argv[1:]:
        d=audit(key)
        print(key,len(d['rows']),[r['line'] for r in d['rows'] if r['result']=='SURVIVED'],flush=True)
