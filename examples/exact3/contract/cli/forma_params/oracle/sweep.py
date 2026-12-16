import csv, hashlib, json, os, shutil, subprocess,sys,tempfile
from pathlib import Path
import check as c

base=['words','index','levels','answers','queries']
def sweep(name,update):
    with tempfile.TemporaryDirectory(dir=c.work) as d:
        root=Path(d)
        subset=base[:1] if name=='words' else base
        tests=c.cases()
        if name=='words': tests=tests.split('fn cli_fp_case(')[0]
        else: tests='fn cli_fp_case('+tests.split('fn cli_fp_case(',1)[1]
        for f in (c.here/'vendor/base').glob('*.lsrk'): shutil.copy(f,root)
        if name!='words': shutil.copy(c.here.parent/'shared.lsrk',root)
        for f in subset: shutil.copy(f+'.lsrk',root)
        for f in ('fault.py','wasm.js'): shutil.copy(c.oracle/f,root)
        (root/'vectors').write_text(tests)
        (root/'order').write_text(''.join(m+'.lsrk\n' for m in subset)+'vectors\n')
        archive=c.oracle/'sweeps'
        archive.mkdir(exist_ok=True)
        record=archive/(name+'.json')
        log=archive/(name+'.tsv')
        pin=subprocess.check_output([c.laser,'--version'],text=True).strip()
        hashes={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(root.iterdir())}
        cmd=['kmutate',name+'.lsrk','--root','.','--fast','python3 fault.py fast','--run','python3 fault.py full','--max','40','--jobs','2','--out','$LOG']
        evidence=dict(compiler=pin,files=hashes,command=cmd)
        if not record.exists() or any(json.loads(record.read_text()).get(k)!=v for k,v in evidence.items()):
            assert update, 'stale sweep '+name
            assert subprocess.run(cmd[:-1]+[str(log)],cwd=root).returncode in (0,1)
        rows=list(csv.DictReader(log.open(),delimiter='\t'))
        assert rows
        evidence.update(sha256=hashlib.sha256(log.read_bytes()).hexdigest(),seeded=len(rows),refused=sum(x['result']=='refused' for x in rows))
        if update: record.write_text(json.dumps(evidence,indent=2)+'\n')
        assert evidence==json.loads(record.read_text())
        return evidence
if __name__=='__main__':
    for m in sys.argv[1:] or base: sweep(m,True)
