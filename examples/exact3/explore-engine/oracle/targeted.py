"""Recheck targeted changes when their executable inputs change.

A targeted change must reach a failing test on a completed trial. Merely
making the input fail to compile is never sufficient for this table.
"""
import hashlib, json, subprocess
from pathlib import Path
import mutate, sample

def run(laser,work,raw,vectors):
    rows=Path('oracle/mutations.tsv').read_text().splitlines()
    previous=json.loads(Path('evidence.json').read_text())['rung2']
    common=dict(sample.common(),driver=sample.digest(['oracle/targeted.py']))
    prior={r['signature']:r for r in previous.get('targeted',[])}
    cache=work/'targeted.jsonl'
    if cache.exists():
        for line in cache.read_text().splitlines():
            if line:
                r=json.loads(line)
                prior[r['signature']]=r
    data=[]
    path=work/'mutant.lsrk'
    with cache.open('a') as saved:
        for row in rows:
            source=mutate.source(raw,vectors,row)
            inputs=dict(common,edit=row,selected=hashlib.sha256(source.encode()).hexdigest())
            key=hashlib.sha256(json.dumps(inputs,sort_keys=True).encode()).hexdigest()
            old,new,*prefix=row.split('\t')
            if key in prior:
                record=prior[key]
                assert record['edit']==[old,new] and record['failed']>0
            else:
                path.write_text(source)
                trial=subprocess.run([laser,'test',path,'--json'],capture_output=True,text=True)
                result=json.loads(trial.stdout)
                assert trial.returncode and result['failed']>0 and [
                    e['status'] for e in result['entries']]==['complete'],(row,trial.stderr[:500],trial.stdout[:500])
                record=dict(signature=key,edit=[old,new],failed=result['failed'],selected=inputs['selected'])
                saved.write(json.dumps(record)+'\n')
                saved.flush()
                print('refused',old,flush=True)
            data.append(record)
    assert len({r['signature'] for r in data})==len(data)
    print('Targeted refusals',len(data),flush=True)
    return dict(targeted=data,targeted_inputs=common,
                targeted_command='$LASER test $CARGO_TARGET_DIR/ee_sessions/mutant.lsrk --json',
                mutations=[[*r['edit'],r['failed']] for r in data])
