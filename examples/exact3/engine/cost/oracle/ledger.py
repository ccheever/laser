"""Check kmutate results against the precise reviewed equivalences."""
from collections import Counter
from pathlib import Path
from sweeps import cached, sha
import csv, json, os, sys

def records(path):
    with path.open(newline='') as f:
        return list(csv.DictReader(f,delimiter='\t',quoting=csv.QUOTE_NONE))

def key(row):
    return tuple(row[k] for k in ['file','line','was','became'])

root=Path(os.environ['CARGO_TARGET_DIR'])/'ec-faults'
entries=records(Path('mutation-survivors.tsv'))
assert all(r['reason'].strip() for r in entries)
report={}
for name in sys.argv[1:]:
    rows=records(root/(name+'.tsv'))
    counts=Counter(r['result'] for r in rows)
    lines=Path(name).read_text().splitlines()
    assert all(r['file']==name and lines[int(r['line'])-1].strip().startswith(r['source']) for r in rows)
    assert len(rows)==(0 if name=='types.lsrk' else 40),name
    assert set(counts)<={'refused','SURVIVED'},counts
    survivors=Counter(key(r) for r in rows if r['result']=='SURVIVED')
    expected=Counter(key(r) for r in entries if r['file']==name)
    assert survivors==expected,(name,survivors-expected,expected-survivors)
    report[name]=dict(seeded=len(rows),refused=counts['refused'],equivalent=counts['SURVIVED'])
    prior=cached(name)
    pin=os.environ['K_PIN']
    if prior and sha((root/(name+'.tsv')).read_bytes())==prior['tsv_sha256']:
        pin=prior['compiler_pin']
    report[name]['compiler_pin']=pin
    print(name,report[name])
if set(sys.argv[1:])==set(p.name for p in Path('.').glob('*.lsrk')):
    (root/'results.json').write_text(json.dumps(report,indent=2)+'\n')
