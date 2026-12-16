"""Bind the recorded sample to its inputs without reseeding it in normal checks."""
import csv
import hashlib
import json
import os
from collections import Counter
from pathlib import Path

RECORD = Path('oracle/sweep.json')
FRESH = Path('oracle/audit3-automatic.tsv')
RETAINED = Path('oracle/update7-automatic.tsv')
TARGETS = ['native.lsrk','door.lsrk','segments.lsrk']

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def inputs():
    names=['order','oracle/faults.py','oracle/wasm.js','oracle/wasm.py',
           'oracle/module.py','oracle/vectors.jsonl','oracle/private.lsrk']
    paths=set(map(Path,names))
    paths.update(Path(name+'.lsrk') for name in Path('order').read_text().split())
    paths.update(Path('vendor').rglob('*.lsrk'))
    paths.update([FRESH, RETAINED, Path('mutation-survivors.tsv')])
    hashes={str(path):sha(path) for path in sorted(paths)}
    # Only this final test was appended after the sample. Keep both hashes.
    before,_=Path('oracle/private.lsrk').read_bytes().split(b'\npub fn test_bg_segments_wrong_scheme')
    hashes['private_before_regression']=hashlib.sha256(before).hexdigest()
    return hashes

def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t',quoting=csv.QUOTE_NONE))

def summary(pin):
    fresh=rows(FRESH)
    assert Counter(r['file'] for r in fresh)==dict.fromkeys(TARGETS,40)
    assert all(r['compiler']==pin for r in fresh)
    retained=[r for r in rows(RETAINED) if r['file'] not in TARGETS]
    assert len(retained)==256
    for row in fresh+retained:
        line=Path(row['file']).read_text().splitlines()[int(row['line'])-1].strip()
        assert line==row['source'],(row,line)
    return dict(fresh=dict(Counter(r['final'] for r in fresh)),
                historical_by_pin=dict(Counter(r['compiler'] for r in retained)))

def verify_sweeps(pin):
    saved=json.loads(RECORD.read_text())
    assert saved['compiler']==pin, 'check the sweep pin'
    current=inputs()
    changed=[p for p in current.keys() | saved['sha256'].keys()
             if current.get(p)!=saved['sha256'].get(p)]
    assert not changed, ('sweep inputs changed',sorted(changed))
    result=summary(pin)
    assert result==saved['counts']
    print('mutation sample inputs verified',flush=True)
    return dict(manifest_sha256=sha(RECORD), **result)

if __name__=='__main__':
    pin=os.environ['K_PIN']
    RECORD.write_text(json.dumps(dict(compiler=pin,targets=TARGETS,counts=summary(pin),
                                      sha256=inputs()),indent=2)+'\n')
    verify_sweeps(pin)
