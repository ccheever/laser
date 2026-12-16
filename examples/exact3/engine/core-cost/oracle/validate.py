"""Only reuse a sweep with identical module text and focused replay closure."""
from pathlib import Path
import csv, json, os, subprocess
from mutate import digest

def rows(p):
    with open(p) as f:return list(csv.DictReader(f,delimiter='\t'))

work=Path(os.environ['CC_WORK'])
keys=['file','line','was','became']
known={tuple(r[k] for k in keys) for r in rows('mutation-survivors.tsv') if r['reason']}
old=json.loads(Path('evidence.json').read_text())['rung2']['kmutate']
results={}
for f in Path("modules").read_text().split():
    if f.startswith('vendor/'):continue
    stamp=digest(f)
    if old.get(f,{}).get('sha256')==stamp:
        print("retained",f,old[f]['compiler'],flush=True)
        results[f]=old[f]
        continue
    print("sweeping",f,flush=True)
    subprocess.run(['bash','oracle/km.sh',f],check=True)
    report=rows(work/(f+'.tsv'))
    assert report
    for r in report:
        if r['result']=='refused':continue
        assert r['result']=='SURVIVED' and tuple(r[k] for k in keys) in known,r
    results[f]=dict(seeded=len(report),refused=sum(r['result']=='refused' for r in report),
                    survived=[r['line'] for r in report if r['result']=='SURVIVED'],
                    compiler=os.environ['K_PIN'],sha256=stamp)
(work/'sweeps.json').write_text(json.dumps(results,indent=2)+'\n')
