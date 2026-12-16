"""Reuse exact samples across compiler updates, recording each original pin."""
from stage import root, work
import csv, hashlib, json, os, subprocess

out=root/'oracle/mutations'
manifest=out/'inputs.json'

def files():
    # Record-only siblings are included with the implementation under test.
    return sorted(p for p in root.glob('*.lsrk') if 'fn ' in p.read_text())

def fingerprint(p):
    oracle=root/'oracle'
    tests=[oracle/'replay.py']
    if p.name=='errors.lsrk':
        tests.extend([oracle/'errors.lsrk',oracle/'vectors.tsv',oracle/'shape.tsv'])
    elif p.name in ('imports.lsrk','styles.lsrk'):
        tests.extend([root/'design_rows.lsrk',oracle/p.name])
    else:
        tests.extend(t for t in oracle.glob('*.lsrk') if t.name not in ('imports.lsrk','styles.lsrk','errors.lsrk'))
        tests.extend(oracle.glob('*.tsv'))
        tests.extend([oracle/'guards.py',oracle/'shape.py'])
    h=hashlib.sha256()
    for t in [p,*sorted(tests)]:
        h.update(str(t.relative_to(root)).encode()+b'\0'+t.read_bytes()+b'\0')
    return h.hexdigest()

def receipt(p,pin):
    tsv=out/(p.stem+'.tsv')
    return dict(pin=pin,inputs_sha256=fingerprint(p),sample_sha256=hashlib.sha256(tsv.read_bytes()).hexdigest())

def record(info):
    manifest.write_text(json.dumps(info,indent=2,sort_keys=True)+'\n')

def sample(paths):
    env=dict(os.environ,WEB_TYPES=str(root.parent/'types.lsrk'))
    info=json.loads(manifest.read_text()) if manifest.exists() else {}
    out.mkdir(exist_ok=True)
    for p in paths:
        dest=work/(p.stem+'.tsv')
        prev=info.get(p.name)
        if prev and (out/dest.name).exists() and prev==receipt(p,prev['pin']):
            print('retained',p.name,prev['pin'],flush=True)
            continue
        dest.unlink(missing_ok=True)
        command=['kmutate',p.name,'--root','.','--max','10','--run','./check.sh replay','--out']
        proc=subprocess.run([*command,dest],cwd=root,env=env)
        assert proc.returncode in [0,1] and dest.exists()
        rows=list(csv.DictReader(dest.open(),delimiter='\t'))
        assert len(rows)==10
        (out/dest.name).write_bytes(dest.read_bytes())
        info[p.name]=receipt(p,os.environ['K_PIN'])
        record(info)
        print(p.name,len(rows),sum(r['result']=='refused' for r in rows),flush=True)

def results():
    counts={}
    info=json.loads(manifest.read_text())
    for p in files():
        tsv=out/(p.stem+'.tsv')
        prev=info[p.name]
        assert prev==receipt(p,prev['pin']),f'Stale mutation results for {p.name}'
        rows=list(csv.DictReader(tsv.open(),delimiter='\t'))
        assert len(rows)==10 and all(r['file']==p.name for r in rows)
        counts[p.name]=dict(tried=len(rows),refused=sum(r['result']=='refused' for r in rows),
                            pin=prev['pin'],output=str(tsv.relative_to(root)))
    return counts

if __name__=='__main__':
    import sys
    sample([root/name for name in sys.argv[1:]])
