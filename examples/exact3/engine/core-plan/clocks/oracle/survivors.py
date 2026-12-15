"""Refuse new survivors and incomplete runs."""
import csv
import json
import os
from pathlib import Path
from pins import pins


def rows(path):
    with open(path) as stream:
        return list(csv.DictReader(stream, delimiter='\t'))


known = {(r['file'],r['line'],r['change']) for r in rows('mutation-survivors.tsv') if r['sample']=='41'}
found = set()
results={}
for file in ['timers','format','live_time']:
    faults=rows(Path(os.environ['TMPDIR'])/(file+'.tsv'))
    assert len(faults)==40 and all(r['result'] in ('refused','SURVIVED') for r in faults)
    for r in faults:
        if r['result']=='SURVIVED':
            found.add((r['file'],r['line'],r['was']+' to '+r['became']))
    results[file]=dict(seeded=len(faults),refused=sum(r['result']=='refused' for r in faults))
print(results)
if known!=found:
    raise SystemExit(f"unexpected survivors {found-known}, stale explanations {known-found}")
Path('mutations.json').write_text(json.dumps(dict(**pins(Path(os.environ["RUST_TREE"]), os.environ["LASER"]), seed=41,command="oracle/mutate.sh",results=results),indent=2)+"\n")
