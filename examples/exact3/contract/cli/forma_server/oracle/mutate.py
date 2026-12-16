from pathlib import Path
import subprocess, hashlib,json,os,sys,tempfile

def verify(names,compiler):
    inputs=['order','imports','oracle/vectors.py','oracle/admission.lsrk','oracle/transactions.lsrk','oracle/trace.py','oracle/extended.py','oracle/fast.py','oracle/wasm.mjs',
            'oracle/vectors.txt','oracle/misuse.lsrk','oracle/mutate.py']
    inputs+=Path('order').read_text().split()+sorted(str(p) for p in Path('vendor/base').glob('*.lsrk'))
    digest=hashlib.sha256(compiler.encode())
    for p in inputs:
        digest.update(p.encode()+b'\0'+Path(p).read_bytes())
    key=digest.hexdigest()
    folder=Path('oracle/mutations')
    folder.mkdir(exist_ok=True)
    reports=[]
    for name in names:
        path=folder/(name+'.json')
        if path.exists() and json.loads(path.read_text())['hash']==key:
            cached=json.loads(path.read_text())
            assert cached['table_hash']==hashlib.sha256((folder/(name+'.tsv')).read_bytes()).hexdigest()
            reports.append(cached)
            continue
        dest=folder/(name+'.tsv')
        cmd=['kmutate',name+'.lsrk','--root','.','--seed','173','--max','40','--jobs','2',
             '--fast','python3 -B oracle/fast.py '+name,'--run','python3 -B oracle/fast.py','--out',str(dest)]
        print(' '.join(cmd),flush=True)
        r=subprocess.run(cmd,capture_output=True,text=True)
        print(r.stdout[-1600:],r.stderr[-500:],flush=True)
        if not dest.is_file() or r.returncode not in (0,1): raise RuntimeError(name)
        import csv
        rows=list(csv.DictReader(dest.open(),delimiter='\t'))
        assert len(rows)==40 and all(x['result'] in ('refused','SURVIVED') for x in rows)
        rec={'seeded':len(rows),'refused':sum(x['result']=='refused' for x in rows),
             'table_hash':hashlib.sha256(dest.read_bytes()).hexdigest(),'hash' :key,'command':' '.join(cmd),'exit':r.returncode,'output':r.stdout[-2000:]}
        path.write_text(json.dumps(rec,indent=2)+'\n')
        reports.append(rec)
    return reports

if __name__=='__main__': verify(sys.argv[1:],os.environ['K_PIN'])
