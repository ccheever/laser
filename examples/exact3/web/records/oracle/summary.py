"""Summarize the per-file kmutate reports and check each survivor's rationale."""
from pathlib import Path
import csv,os,sys,hashlib,json
from collections import Counter
from sweep_inputs import fingerprint
current=fingerprint()

folder=Path(os.environ['TMPDIR'])
with Path('mutation-survivors.tsv').open() as f:
    reasons={(r['file'],r['line'],r['change']):r['reason'] for r in csv.DictReader(f,delimiter='\t')}
selected=set(sys.argv[1:])
previous=json.loads(Path('mutations.json').read_text()) if selected else None
assert selected <= {p.name for p in Path('.').glob('*.lsrk')}
report={}
unexplained=[]
seen=set()
for source in sorted(Path('.').glob('*.lsrk')):
    name=source.name
    digest=hashlib.sha256(source.read_bytes()).hexdigest()
    if selected and name not in selected:
        prior=previous['files'][name]
        assert prior['source_sha256']==digest,'Sweep changed source '+name
        prior.setdefault('compiler',previous.get('compiler'))
        assert prior['compiler'] and prior['survived']==sum(k[0]==name for k in reasons)
        seen.update(k for k in reasons if k[0]==name)
        report[name]=prior
        continue
    with (folder/(name+'.tsv')).open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    counts=Counter(r['result'] for r in rows)
    lines=source.read_text().splitlines()
    for r in rows:
        assert r['file']==name and r['was'] in lines[int(r['line'])-1],r
        if r['result']=='SURVIVED':
            key=(name,r['line'],r['was']+' to '+r['became'])
            seen.add(key)
            if key not in reasons: unexplained.append(key)
    report[name]=dict(inputs_sha256=current,compiler=os.environ['LASER_PIN'],source_sha256=digest,
        seeded=len(rows),refused=counts['refused'],survived=counts['SURVIVED'],
        timeout=len(rows)-counts['refused']-counts['SURVIVED'])
totals={k:sum(r[k] for r in report.values()) for k in ('seeded','refused','survived','timeout')}
print(totals)
if unexplained:sys.exit('Unexplained survivors: '+str(unexplained))
if reasons.keys()-seen:sys.exit('Stale reasons: '+str(reasons.keys()-seen))
Path('mutations.json').write_text(json.dumps(dict(command='python3 -B oracle/sweep.py',updated=sorted(selected or report),totals=totals,files=report),indent=2)+'\n')
