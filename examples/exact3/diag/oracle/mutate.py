"""Require the specific witness for each mutation to fail on a compiled test."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys

work = Path(sys.argv[1])
source = (work / 'replay.lsrk').read_text()
# The full suite has already run on unchanged K. A different test failing
# must never mask a surviving mutation in the assigned vector.
witness = re.compile(r'^pub fn (test_\w+)\(\) -> bool:\n(?:\t[^\n]*\n|\n)*', re.M)
tests = {m[1]: m[0] for m in witness.finditer(source)}
definitions = witness.sub('', source)
rows = []
for line in Path('oracle/mutations.tsv').read_text().splitlines():
    name, old, new, case = line.split('\t')
    if case.isdigit():
        case = f'test_dg_vector_{int(case):03}'
    if old not in definitions:
        raise ValueError(name + ' absent')
    path = work / 'mutant.lsrk'
    path.write_text(definitions.replace(old, new, 1) + '\n' + tests[case])
    proc = subprocess.run([os.environ['LASER'], 'test', path, '--target=native64', '--json'],
                          capture_output=True, text=True)
    try:
        data = json.loads(proc.stdout)
        entry, = data['entries']
        refused = (proc.returncode == 1 and data['failed'] == 1 and not data['ok']
                   and data['test_report_version'] == 2 and data['entry_errors'] == 0
                   and Path(entry['path']) == path and entry['status'] == 'complete'
                   and not entry['fuel_exhausted'] and len(entry['tests']) == 1
                   and entry['tests'][0]['name'] == case and entry['tests'][0]['status'] == 'failed')
    except (ValueError, KeyError):
        refused = False
    print(name, case, proc.stdout[:250], proc.stderr[:180], flush=True)
    rows.append(dict(name=name, case=case, refused=refused))
(work / 'mutations.json').write_text(json.dumps(rows))
if not all(row['refused'] for row in rows):
    sys.exit(1)
