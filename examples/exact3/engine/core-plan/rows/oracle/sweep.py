"""Resample only changed implementations and retain the other pinned samples."""
from pathlib import Path
import collections,csv,hashlib,json,os,subprocess,sys
dest=Path(os.environ['CARGO_TARGET_DIR'])/'cp_rows/sweep'
dest.mkdir(exist_ok=True,parents=True)
fields=['file','line','was','became','result','pin','source_sha256']
def digest(file):
    return hashlib.sha256(Path(file).read_bytes()).hexdigest()
def read(path):
    with open(path) as source:
        return list(csv.DictReader(source,delimiter='\t'))
os.environ['CP_ROWS_PARENT']=str(Path('..').resolve())
rows=read('oracle/sweep.tsv')
old_pin=json.loads(Path('evidence.json').read_text())['compiler']
for row in rows:
    row.setdefault('pin',old_pin)
    row.setdefault('source_sha256',digest(row['file']))
equivalent={tuple(row[k] for k in fields[:4]) for row in read('mutation-survivors.tsv')}
implementations={path.name for path in Path('.').glob('*.lsrk') if not path.stem.endswith('_types')}
covered={r['file'] for r in rows if r['source_sha256']==digest(r['file'])}
requested={Path(f).stem+'.lsrk' for f in sys.argv[1:]}
selected=requested or (implementations-covered)
assert selected<=implementations
for file in sorted(selected):
    name=Path(file).stem
    n=40 if name in ['index','readers','roots'] else 12
    log=dest/(name+'.tsv')
    log.unlink(missing_ok=True)
    cmd='if test -n "${LANE_ROOT:-}"; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/mutant.py '+name
    result=subprocess.run(['kmutate',file,'--max',str(n),'--root','.','--run',cmd,'--out',log])
    assert result.returncode in (0,1)
    sample=read(log)
    assert sample and len(sample)<=n,name
    for row in sample:
        assert row['file']==file
        row.update(pin=os.environ['K_PIN'],source_sha256=digest(file))
    rows=[row for row in rows if row['file']!=file]+sample
rows.sort(key=lambda r:r['file'])
with open('oracle/sweep.tsv','w') as stream:
    w=csv.writer(stream,delimiter='\t',lineterminator='\n')
    w.writerow(fields)
    w.writerows([[row[k] for k in fields] for row in rows])
for row in rows:
    if row['result']=='SURVIVED':equivalent.remove(tuple(row[k] for k in fields[:4]))
    else:assert row['result']=='refused'
assert not equivalent
if not requested:assert {r['file'] for r in rows if r['source_sha256']==digest(r['file'])}==implementations
print(len(rows),dict(collections.Counter(row['result'] for row in rows)))
