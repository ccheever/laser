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

# Only these groups share the cli_k library. Other groups run their
# own complete checks, including independent integration when present.
adapters = ('render','paths','agent','grants','proof')
results = {}
failed = []
for group in groups:
    name = group['group']
    check = Path(name) / 'check.sh'
    if not check.is_file():
        continue
    command = ['./'+str(check)]
    if name in adapters:
        command.append('--group')
    status = subprocess.call(command)
    evidence = check.with_name('evidence.json')
    results[name] = dict(command=' '.join(command), exit=status, evidence=str(evidence))
    if status or not evidence.is_file():
        failed.append(name)
render = json.loads(Path('render/evidence.json').read_text())
index = {k: render[k] for k in ('host', 'exact3_pin', 'compiler_pin', 'rustc_version', 'inventory')}
integrated = [name for name in adapters if name in results]
# Retain audit failures but still compare suites if every library built.
def ready(group):
    path = Path(group)/'evidence.json'
    if not path.is_file():
        return False
    report = json.loads(path.read_text())
    errors = report.get('failed_steps', [])
    return bool(errors) and all(e.startswith('audit_') for e in errors)

# A separate group's failure remains in failed_groups and fails the
# root command. It does not prevent testing the combined adapter.
if all(ready(group) for group in failed if group in integrated):
    import os
    command = ['python3','-u','oracle/check.py','--suites',','.join(integrated)]
    status = subprocess.call(command)
    suite = Path(os.environ['CARGO_TARGET_DIR'])/'contract-check/suites.json'
    report = json.loads(suite.read_text())
    assert report['integration_groups']==integrated and report['compiler_pin']==index['compiler_pin']
    index.update(integration_command=' '.join(command), integration_exit=status,
                 rungs=report['rungs'], failed_steps=report['failed_steps'])
    for k in ('integration_groups','integration_delta','integration_tmpdir','integration_target'):
        if k in report:
            index[k]=report[k]
    if status:
        failed.append('integration')
index.update(groups=results, failed_groups=failed)
Path('evidence.json').write_text(json.dumps(index, indent=2)+'\n')
raise SystemExit(int(bool(failed)))
