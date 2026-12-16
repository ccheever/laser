"""Hash the actual replay closure, including the vector program and the tools."""
import csv
import hashlib
import json
from pathlib import Path
import re
import shutil
from group_runner import run, work, repo, evidence, failures

def sweep(name):
    from audit_gate import before_audit
    before_audit()
    stage=work/('mutate-'+name)
    if stage.exists(): shutil.rmtree(stage)
    stage.mkdir()
    suite='words' if name=='values' else name
    test=suite+'_test.lsrk'
    pending=[test]
    while pending:
        path=work/pending.pop()
        if (stage/path.name).exists(): continue
        shutil.copyfile(path,stage/path.name)
        pending.extend(re.findall(r'^from "([^"]+)" import ',path.read_text(),re.M))
    shutil.copyfile(repo/'oracle/mutate.py',stage/'mutate.py')
    shutil.copyfile(repo.parent/'shared/oracle/wasm.js',stage/'wasm.js')
    root=name+'.lsrk'
    target=work/(name+'.tsv')
    inputs=[*stage.iterdir(),repo/'oracle'/(suite+'.tsv'),Path(shutil.which('kmutate'))]
    if suite=='words': inputs.append(repo/'oracle/values.tsv')
    inputs=sorted(inputs,key=lambda p:p.name)
    assert (stage/root).exists() and len({p.name for p in inputs})==len(inputs)
    hashes={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in inputs}
    pin=evidence['compiler_pin']
    digest=hashlib.sha256((pin+json.dumps(hashes,sort_keys=True)).encode()).hexdigest()
    prefix='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; exec '
    fast=prefix+'python3 mutate.py '+suite
    full=prefix+'"$LASER" test '+test
    args=['kmutate',root,'--root','.', '--jobs','2','--max','40','--seed','1',
          '--timeout','240','--out',target,'--fast',fast,'--run',full]
    saved=repo/'oracle/audit'/(name+'.json')
    old=json.loads(saved.read_text()) if saved.is_file() else {}
    if old.get('compiler_pin')==pin and old.get('inputs')==hashes and old.get('sha256')==digest:
        entry=dict(old,reused=True)
        evidence['rungs']['2'].append(entry)
    else:
        run(2,'audit_'+name,args,cwd=stage,exits=(0,1))
        rows=list(csv.DictReader(target.open(),delimiter='\t'))
        assert rows and all(row['result'] in ('refused','SURVIVED') for row in rows)
        survivors=[r for r in rows if r['result']=='SURVIVED']
        entry=evidence['rungs']['2'][-1]
        entry.update(seeded=len(rows),refused=len(rows)-len(survivors),survivors=survivors,
                     compiler_pin=pin,sha256=digest,inputs=hashes)
        saved.parent.mkdir(exist_ok=True)
        saved.write_text(json.dumps(entry,indent=2)+'\n')
    assert entry['name']=='audit_'+name and 0<entry['seeded']<=40
    survivors=entry['survivors']
    assert len(survivors)+entry['refused']==entry['seeded']
    known={tuple(r[:4]) for r in list(csv.reader((repo/'mutation-survivors.tsv').open(),delimiter='\t'))[1:] if r[0]==root and r[4]}
    if known!={(r['file'],r['line'],r['was'],r['became']) for r in survivors}:
        print(survivors)
        failures.append('audit_'+name)
