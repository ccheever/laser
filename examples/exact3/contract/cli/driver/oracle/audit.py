import csv
import hashlib
import json
import os
import shutil
import subprocess
from pathlib import Path
from stage import root, work

def sweep(module, replay, dependencies):
    d = work/('audit_'+module.stem)
    d.mkdir(exist_ok=True)
    for f in dependencies:
        shutil.copy(f,d)
    shutil.copy(module,d)
    (d/'tests').write_text(replay)
    digest = hashlib.sha256(os.environ['K_PIN'].encode())
    for f in sorted(d.iterdir()):
        digest.update(f.name.encode())
        digest.update(f.read_bytes())
    key=digest.hexdigest()
    record=work/(module.stem+'-audit.json')
    if record.exists():
        cached=json.loads(record.read_text())
        if cached['sha256']==key: return cached
    out=work/(module.stem+'-mutations.tsv')
    cmd='if [ -n "$DRIVER_ENV" ]; then . "$DRIVER_ENV"; fi; cat '+module.name+' tests > replay.lsrk && "$LASER" test replay.lsrk --json'
    args=['kmutate',module.name,'--root','.','--seed','1','--run',cmd,'--out',str(out)]
    with (work/(module.stem+'-audit.log')).open('w') as log:
        status=subprocess.call(args,cwd=d,stdout=log,stderr=subprocess.STDOUT)
    rows=list(csv.DictReader(out.open(),delimiter='\t'))
    assert status in (0,1) and rows and all(r['result'] in ('refused','SURVIVED') for r in rows)
    report=dict(name='kmutate_'+module.stem,command=args[:-1]+['$WORK/'+out.name],sha256=key,
                seeded=len(rows),refused=sum(r['result']=='refused' for r in rows),
                survivors=[r for r in rows if r['result']=='SURVIVED'],exit=status)
    record.write_text(json.dumps(report,indent=2)+'\n')
    return report
