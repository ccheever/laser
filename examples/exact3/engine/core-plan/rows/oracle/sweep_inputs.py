"""Verify retained fault samples before using their counts as evidence."""
from pathlib import Path
import collections,csv,hashlib,json

manifest=Path('oracle/sweep-inputs.json')
implementations={p.name for p in Path('.').glob('*.lsrk') if not p.stem.endswith('_types')}

def digest(file):
    return hashlib.sha256(Path(file).read_bytes()).hexdigest()

def read(path):
    with open(path) as source:
        return list(csv.DictReader(source,delimiter='\t'))

def inputs():
    files=set(Path('.').glob('*.lsrk'))
    files.update(p for p in Path('vendor').rglob('*') if p.is_file())
    files.update(Path('oracle').glob('*.lsrk'))
    files.update(Path('oracle/adapter').glob('*_checks.rs'))
    files.update(Path('oracle/adapter',s+'.rs') for s in ('index','readers','audit'))
    files.update(Path('oracle',s+'.py') for s in
                 'sweep sweep_inputs mutant owners maps trace source cohort snapshots witness'.split())
    files.update(Path('oracle',s) for s in
                 'maps.tsv maps.rs trace.jsonl wasm.js walk.rs witness.rs'.split())
    files.update(Path('../shared',s+'.lsrk') for s in
                 'kept_types kept value_loan_types value_loans'.split())
    files.update(map(Path,['join.txt','check.sh','../types.lsrk','../vendor/base/text.lsrk',
                           '../vendor/plan/shared/records.lsrk','../vendor/plan/shared/values.lsrk']))
    return {str(p):digest(p) for p in sorted(files)}

def snapshot(table,pin):
    rows=read(table)
    totals=collections.Counter(r['file'] for r in rows)
    assert set(totals)==implementations and max(totals.values())<=40
    reasons=read('mutation-survivors.tsv')
    key=lambda r:tuple(r[k] for k in ('file','line','was','became'))
    remaining=collections.Counter(key(r) for r in reasons if r['reason'].strip())
    hashes=inputs()
    for r in rows:
        assert r['pin']==pin and r['source_sha256']==hashes[r['file']],r
        if r['result']=='SURVIVED':
            remaining[key(r)]-=1
        else:assert r['result']=='refused',r
    assert not any(remaining.values()),remaining
    return dict(compiler=pin,inputs=hashes,results_sha256=digest(table),
                reasons_sha256=digest('mutation-survivors.tsv'),samples=totals,
                refused=len(rows)-len(reasons),equivalent=len(reasons))

def verify(pin):
    actual=snapshot('oracle/sweep.tsv',pin)
    expected=json.loads(manifest.read_text())
    changed=[k for k in actual['inputs'] if actual['inputs'][k]!=expected['inputs'].get(k)]
    assert actual==expected,('stale mutation results',changed)
    return dict(command='verify cached mutation inputs and results',exit=0,
                sha256=digest(manifest),files=len(implementations),
                refused=actual['refused'],equivalent=actual['equivalent'])
