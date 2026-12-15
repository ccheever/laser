"""Summarize the per-file kmutate reports and check each survivor's rationale."""
from pathlib import Path
import csv,os,sys,hashlib,json
from collections import Counter

folder=Path(os.environ['TMPDIR'])
with Path('mutation-survivors.tsv').open() as f:
    reasons={(r['file'],r['line'],r['change']):r['reason'] for r in csv.DictReader(f,delimiter='\t')}
report={}
unexplained=[]
seen=set()
for source in sorted(Path('.').glob('*.lsrk')):
    name=source.name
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
    report[name]=dict(source_sha256=hashlib.sha256(source.read_bytes()).hexdigest(),
        seeded=len(rows),refused=counts['refused'],survived=counts['SURVIVED'],
        timeout=len(rows)-counts['refused']-counts['SURVIVED'])
totals={k:sum(r[k] for r in report.values()) for k in ('seeded','refused','survived','timeout')}
print(totals)
if unexplained:sys.exit('Unexplained survivors: '+str(unexplained))
if reasons.keys()-seen:sys.exit('Stale reasons: '+str(reasons.keys()-seen))
Path('mutations.json').write_text(json.dumps(dict(compiler=os.environ['LASER_PIN'],command='python3 -B oracle/sweep.py',totals=totals,files=report),indent=2)+'\n')
