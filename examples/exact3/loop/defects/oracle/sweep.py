"""Replays only fixed vectors in a private directory per fault."""
import os, tempfile, subprocess, sys, json, shutil, hashlib, csv
from pathlib import Path
import replay

def inputs(file):
    first=['rows.lsrk','escapes.lsrk','format.lsrk','shape.lsrk','observation.lsrk']
    group=first if file in first else Path('order').read_text().splitlines()
    if file=="rows.lsrk": group=first
    return group

def fingerprint(file):
    h=hashlib.sha256(os.environ['K_PIN'].encode())
    files=inputs(file)+['oracle/sweep.py','oracle/replay.py','oracle/rows.jsonl']
    if file!='rows.lsrk': files+=['oracle/calls.jsonl']
    for path in [*map(Path,files),*sorted(Path('vendor').rglob('*.lsrk'))]:
        h.update(path.read_bytes())
    return h.hexdigest()

def fault(file):
    with tempfile.TemporaryDirectory() as name:
        d=Path(name)
        for p in Path('vendor/base').glob('*.lsrk'): shutil.copy(p,d)
        source='\n'.join(Path(x).read_text() for x in inputs(file))
        cases=list(replay.tests())
        if file=='rows.lsrk':
            cases=[t for t in cases if t.startswith('pub fn test_lo_defects_row_')]
        (d/'replay.lsrk').write_text(source+'\n'+'\n'.join(cases))
        p=subprocess.run([os.environ['LASER'],'test','replay.lsrk','--json'],cwd=d,stdout=subprocess.PIPE)
        if p.returncode: return 1
        j=json.loads(p.stdout)
        assert j['ok'] and j['passed']==len(cases)>0 and j['entry_errors']==0
        assert [x['status'] for x in j['entries']]==['complete']
    return 0

def check(file,run=False):
    key=Path(file).stem
    path=Path(f'oracle/{key}.tsv')
    cache=path.with_suffix('.sha256')
    cmd=['kmutate',file,'--root','.','--run',f'python3 -B oracle/sweep.py fault {file}',
         '--jobs','2','--max','10','--timeout','150','--out',str(path)]
    if not cache.exists() or cache.read_text().strip()!=fingerprint(file):
        if not run: raise RuntimeError(f'Stale mutation sweep: {file}')
        path.unlink(missing_ok=True)
        p=subprocess.run(cmd)
        assert p.returncode in (0,1) and path.exists()
        cache.write_text(fingerprint(file)+'\n')
    with path.open() as f: rows=list(csv.DictReader(f,delimiter='\t'))
    assert rows and all(r['result'] in ('refused','SURVIVED') for r in rows)
    return dict(command=cmd,total=len(rows),refused=sum(r['result']=='refused' for r in rows),hash=fingerprint(file))

if __name__=='__main__':
    if sys.argv[1]=='fault': sys.exit(fault(sys.argv[2]))
    for file in sys.argv[1:]: print(check(file,True),flush=True)
