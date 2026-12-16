"""Pin the exact kmutate inputs. Recreate only after running the selected sweeps."""
import csv, hashlib, json, os, sys
from pathlib import Path
root=Path(os.environ['CARGO_TARGET_DIR'])/(Path.cwd().name+'-run')
music=Path.cwd().name=='music'
modules=['exm1','track'] if music else ['pages']
join='replay.lsrk' if music else 'pages_check.lsrk'
paths=['oracle/sweep.py','oracle/clang','oracle/sweep_record.py','mutation-survivors.tsv']
paths+=['oracle/boundaries.lsrk','oracle/replay.py','oracle/harvest.py','oracle/capture.rs'] if music else ['oracle/pages.lsrk','oracle/page_vectors.py','oracle/pages.sh','oracle/base.py','modules']
paths+=sorted(str(p) for p in Path('vendor').rglob('*.lsrk'))
paths+=sorted(str(p) for p in Path('.').glob('*.lsrk') if p.read_bytes() in (root/join).read_bytes())
def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()
data=dict(compiler=os.environ['K_PIN'],seed=2,maximum=40,jobs=2,join=sha(root/join),
          sources={p:sha(Path(p)) for p in paths},sweeps={})
dest=Path('oracle/sweeps')
manifest=dest/'inputs.json'
writing=sys.argv[1:]==['record']
if writing:dest.mkdir(exist_ok=True)
ledger={tuple(line.split('\t')[:2]) for line in Path('mutation-survivors.tsv').read_text().splitlines()}
for name in modules:
    saved=dest/(name+'.tsv')
    if writing:
        work=root/'sweep'/name
        assert (work/'before').read_bytes()+Path(name+'.lsrk').read_bytes()+(work/'after').read_bytes()==(root/join).read_bytes()
        saved.write_bytes((work/'result.tsv').read_bytes())
    rows=list(csv.DictReader(saved.open(),delimiter='\t'))
    assert len(rows)==40 and all(row['result'] in ['refused','SURVIVED'] for row in rows)
    survived=[row for row in rows if row['result']=='SURVIVED']
    assert all((row['file'],row['line']) in ledger for row in survived)
    data['sweeps'][name]=dict(sha256=sha(saved),attempts=len(rows),refused=len(rows)-len(survived),equivalent=len(survived))
if writing:manifest.write_text(json.dumps(data,indent=2)+'\n')
assert data==json.loads(manifest.read_text()),'Changed sweep inputs or outputs'
print('Verified mutation sweep inputs and results',data['sweeps'])
