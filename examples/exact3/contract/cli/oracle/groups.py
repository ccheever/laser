"""Run all available group checks and retain failed commands in the index."""
import csv
import json
from pathlib import Path
import subprocess
import sys

groups = list(csv.DictReader(open('GROUPS.tsv'), delimiter='\t'))
if sys.argv[1:] == ['bench']:
    raise SystemExit(subprocess.call(['./render/check.sh', 'bench']))
if sys.argv[1:]:
    raise SystemExit('usage: ./check.sh [bench]')

results = {}
failed = []
for group in groups:
    name = group['group']
    check = Path(name) / 'check.sh'
    if not check.is_file():
        continue
    status = subprocess.call(['./'+str(check)])
    evidence = check.with_name('evidence.json')
    results[name] = dict(command='./'+str(check), exit=status, evidence=str(evidence))
    if status or not evidence.is_file():
        failed.append(name)
render = json.loads(Path('render/evidence.json').read_text())
index = {k: render[k] for k in ('host', 'exact3_pin', 'compiler_pin', 'rustc_version', 'inventory')}
index.update(groups=results, failed_groups=failed)
Path('evidence.json').write_text(json.dumps(index, indent=2)+'\n')
raise SystemExit(int(bool(failed)))
