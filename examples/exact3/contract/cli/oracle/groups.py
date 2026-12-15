"""Run all available group checks and retain failed commands in the index."""
from concurrent.futures import ThreadPoolExecutor
import csv
import os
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
adapters = ('render','paths','agent','grants')
results = {}
failed = []


def run_group(name):
    check = Path(name) / 'check.sh'
    command = ['./'+str(check)]
    if name in adapters:
        command.append('--group')
    evidence = check.with_name('evidence.json')
    before = evidence.stat().st_mtime_ns if evidence.is_file() else None
    status = subprocess.call(command)
    print(name, 'exit', status, flush=True)
    result = dict(command=' '.join(command), exit=status, evidence=str(evidence))
    if not evidence.is_file() or evidence.stat().st_mtime_ns == before:
        result['error'] = 'no new evidence'
    else:
        try:
            report = json.loads(evidence.read_text())
            for key in ('compiler_pin', 'exact3_pin'):
                result[key] = report[key]
        except (ValueError, KeyError) as err:
            result['error'] = str(err)
    return result


def record(name, result):
    if any(result.get(key) != index[key] for key in ('compiler_pin','exact3_pin')):
        result.setdefault('error','pin mismatch')
    results[name] = result
    if result['exit'] or 'error' in result:
        failed.append(name)


# These independent drivers have separate scratch directories and take
# at most two workers apiece in the lane. Other writers run serially.
order = ('agent','paths','grants','render')
workers = 2 if os.environ.get('CARGO_BUILD_JOBS') in ('1','2') else 1
with ThreadPoolExecutor(max_workers=workers) as pool:
    checked = dict(zip(order, pool.map(run_group, order)))
render = json.loads(Path('render/evidence.json').read_text())
index = {k: render[k] for k in ('host', 'exact3_pin', 'compiler_pin', 'rustc_version', 'inventory')}
for name in adapters:
    record(name, checked[name])
integrated = list(adapters)
# Retain audit failures but still compare suites if every library built.
def ready(group):
    path = Path(group)/'evidence.json'
    if 'error' in results[group] or not path.is_file():
        return False
    report = json.loads(path.read_text())
    errors = report.get('failed_steps', [])
    return bool(errors) and all(e.startswith('audit_') for e in errors)

# A separate group's failure remains in failed_groups and fails the
# root command. It does not prevent testing the combined adapter.
if all(ready(group) for group in failed if group in integrated):
    command = ['python3','-u','oracle/check.py','--suites',','.join(integrated)]
    status = subprocess.call(command)
    suite = Path(os.environ['CARGO_TARGET_DIR'])/'contract-check/suites.json'
    report = json.loads(suite.read_text())
    assert report["integration_groups"]==integrated and report["compiler_pin"]==index["compiler_pin"]
    index.update(integration_command=' '.join(command), integration_exit=status,
                 rungs=report['rungs'], failed_steps=report['failed_steps'])
    for k in ('integration_groups','integration_delta','integration_tmpdir','integration_target','required_cases'):
        if k in report:
            index[k]=report[k]
    if status:
        failed.append('integration')
for group in groups:
    name = group['group']
    if name not in adapters and (Path(name)/'check.sh').is_file():
        record(name, run_group(name))
index.update(groups=results, failed_groups=failed)
Path('evidence.json').write_text(json.dumps(index, indent=2)+'\n')
raise SystemExit(int(bool(failed)))
