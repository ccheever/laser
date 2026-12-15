"""Report actual kmutate output and require one current explanation per survivor."""
import csv
import hashlib
import json
import re
import sys
from collections import Counter
from pathlib import Path

dest = Path(sys.argv[1])
files = sorted(sys.argv[2:])
def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter='\t'))

def identity(r):
    return tuple(r[k] for k in ('file','line','was','became'))

expected = Counter(identity(r) for r in read(Path('mutation-survivors.tsv'))
                   if r['file'] in files and r['reason'].strip())
found = Counter()
total = Counter()
out = dest/'mutation-results.tsv'
with out.open('w') as f:
    table = csv.writer(f, delimiter='\t', lineterminator='\n')
    table.writerow('file possible seeded refused timeout survived sha256'.split())
    for name in files:
        path = dest/'faults'/Path(name).stem
        rows = read(path.with_suffix('.tsv'))
        log = path.with_suffix('.log').read_text()
        possible = int(re.search(r'(\d+) possible faults', log)[1])
        counts = Counter(r['result'] for r in rows)
        if ('unchanged copy passed' not in log or len(rows) != min(possible,40)
                or any(r['file'] != name for r in rows)
                or counts.keys() - {'SURVIVED','refused'}):
            raise SystemExit(f'Invalid campaign, timeout or failed baseline for {name}')
        found.update(identity(r) for r in rows if r['result']=='SURVIVED')
        total.update(counts)
        table.writerow([name,possible,len(rows),counts['refused'],counts['timeout'],
                        counts['SURVIVED'],hashlib.sha256(Path(name).read_bytes()).hexdigest()])
if found != expected:
    raise SystemExit(f'Unexplained changes {found-expected}, stale explanations {expected-found}')
summary = dict(files=len(files),seed=1,max_per_file=40,seeded=sum(total.values()),
               refused=total['refused'],survived=total['SURVIVED'],timeout=total['timeout'],
               table_sha256=hashlib.sha256(out.read_bytes()).hexdigest())
(dest/'campaign.json').write_text(json.dumps(summary,indent=2)+'\n')
print('kmutate',summary)
