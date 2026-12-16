"""Only reuse a sweep with identical module text and focused replay closure."""
from pathlib import Path
import csv, json, os, subprocess
from mutate import digest,inputs

def rows(p):
    with open(p) as f:return list(csv.DictReader(f,delimiter='\t'))

work=Path(os.environ['CC_WORK'])
keys=['file','line','was','became']
known={tuple(r[k] for k in keys) for r in rows('mutation-survivors.tsv') if r['reason']}
old=json.loads(Path('evidence.json').read_text())['rung2']['kmutate']
results={}
(work/'sweep-inputs.json').write_text(json.dumps(inputs(),indent=2)+'\n')
failures=[]

for f in Path("modules").read_text().split():
    if f.startswith('vendor/'):continue
    stamp=digest(f)
    if old.get(f,{}).get('sha256')==stamp and old[f]['compiler']==os.environ['K_PIN']:
        print("retained",f,old[f]['compiler'],flush=True)
        results[f]=old[f]
        continue
    print("sweeping",f,flush=True)
    subprocess.run(['bash','oracle/km.sh',f],check=True)
    report=rows(work/(f+'.tsv'))
    assert report
    for r in report:
        if r['result']=='refused':continue
        if r['result']!='SURVIVED' or tuple(r[k] for k in keys) not in known:
            failures.append(r)
            print('unexplained',r,flush=True)
    results[f]=dict(seeded=len(report),refused=sum(r['result']=='refused' for r in report),
                    survived=[r['line'] for r in report if r['result']=='SURVIVED'],
                    compiler=os.environ['K_PIN'],sha256=stamp)
(work/'sweeps.json').write_text(json.dumps(results,indent=2)+'\n')
if failures: raise SystemExit(failures)
for name,record in results.items():
    assert record['seeded']==record['refused']+len(record['survived'])>0,name
    assert record['compiler']==os.environ['K_PIN']
    for line in record['survived']:
        assert any(file==name and pos==line for file,pos,_,_ in known),(name,line)
