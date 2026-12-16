"""Receipts bind the sampled faults to the exact replay inputs."""
import hashlib, json, os
from pathlib import Path

def inputs(name):
    paths=[Path('oracle')/f for f in ('mutant.py','mutate.py','program.py','replay.py',
            'vectors.txt','held_private.lsrk')]
    if name!='held': paths.append(Path('oracle/private.lsrk'))
    paths.extend(Path('.').glob('*.lsrk'))
    paths.extend(Path('vendor').rglob('*.lsrk'))
    paths.extend(map(Path,('../shared/revisions.lsrk','../types.lsrk','../oracle/wasm.js',
                           '../oracle/test_reports.py','mutation-survivors.tsv')))
    return dict(compiler=os.environ['K_PIN'],seed=1,limit=40,
                files={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(paths)})

def key(row):
    return tuple(row[k] for k in ('file','line','was','became'))

def verify(name,rows):
    import csv
    with open('mutation-survivors.tsv') as f:
        equivalent={key(r) for r in csv.DictReader(f,delimiter='\t') if r['reason'].strip()}
    # kmutate records the line and operator but no column. Both 'or'
    # occurrences and both '>' occurrences on the bounds guard are eligible.
    from collections import Counter
    lines=Path(name+'.lsrk').read_text().splitlines()
    assert 0<len(rows)<=40
    for (_,line,old,_),count in Counter(map(key,rows)).items():
        assert count<=max(1,lines[int(line)-1].count(old)),(line,old,count)
    if name=='held': assert len(rows)==40
    for r in rows:
        assert r['file']==name+'.lsrk',r
        assert r['result']=='refused' or (r['result']=='SURVIVED' and key(r) in equivalent),r
    return dict(trials=len(rows),refused=sum(r['result']=='refused' for r in rows))

def verify_saved():
    found={}
    for path in sorted(Path('oracle/samples').glob('*.json')):
        name=path.stem
        sample=json.loads(path.read_text())
        if sample['inputs']!=inputs(name):
            raise RuntimeError('stale snapshot sample, rerun ./check.sh mutate '+name)
        found[name]=verify(name,sample['rows'])
    assert 'held' in found
    return found
