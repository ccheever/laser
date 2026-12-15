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
if sys.argv[1:] == ['--shared']:
    raise SystemExit(subprocess.call(['./shared/check.sh']))
lead_only = sys.argv[1:] == ['--lead']
if sys.argv[1:] and not lead_only:
    raise SystemExit('usage: ./check.sh [bench | --shared | --lead]')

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
    if name in adapters:
        # Keep the original process, loans and evidence between phases.
        proc = subprocess.Popen(command, env={**os.environ, 'CLI_SCHEDULE_AUDIT':'1'},
                                stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                text=True, errors='replace')
        for line in proc.stdout:
            if line.strip() == 'CLI_READY_FOR_AUDIT':
                return (proc, evidence, before)
            print(name, line, end='', flush=True)
        status = proc.wait()
    else:
        status = subprocess.call(command)
    return outcome(name, command, status, evidence, before)


def finish_audit(name, handle):
    if isinstance(handle, dict):
        return handle
    proc, evidence, before = handle
    with proc:
        proc.stdin.write('audit\n')
        proc.stdin.close()
        for line in proc.stdout:
            print(name, line, end='', flush=True)
        status = proc.wait()
    return outcome(name, proc.args, status, evidence, before)


def outcome(name, command, status, evidence, before):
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
shared = run_group('shared')
order = ('agent','paths','grants','render')
workers = 2 if os.environ.get('CARGO_BUILD_JOBS') in ('1','2') else 1
suite = Path(os.environ['CARGO_TARGET_DIR'])/'contract-check/suites.json'
command = ['python3','-u','oracle/check.py','--suites',','.join(adapters)]
integration = None
with ThreadPoolExecutor(max_workers=workers) as pool:
    staged = dict(zip(order, pool.map(run_group, order)))
    if all(isinstance(h, tuple) for h in staged.values()):
        suite.unlink(missing_ok=True)
        integration = pool.submit(subprocess.call, command)
    # Integration only reads the agent libraries. Its Cargo target is
    # separate from the mutation runner. Wait for it before resuming
    # paths, which can refresh a changed filesystem dependency.
    checked = {name: pool.submit(finish_audit, name, staged[name])
               for name in ('agent','grants','render')}
    if integration is not None:
        integration = integration.result()
    checked['paths'] = pool.submit(finish_audit, 'paths', staged['paths'])

render = json.loads(Path('render/evidence.json').read_text())
index = {k: render[k] for k in ('host', 'exact3_pin', 'compiler_pin', 'rustc_version', 'inventory')}
record('shared', shared)
for name in adapters:
    record(name, checked[name].result())
if integration is not None:
    index.update(integration_command=' '.join(command), integration_exit=integration)
    report = json.loads(suite.read_text()) if suite.is_file() else {}
    if (report.get('integration_groups') != list(adapters)
            or any(report.get(k)!=index[k] for k in ('exact3_pin','compiler_pin'))):
        index['failed_steps'] = ['missing or mismatched integration evidence']
        failed.append('integration')
    else:
        for k in ('rungs','failed_steps','integration_groups','integration_delta',
                  'integration_tmpdir','integration_target','required_cases'):
            if k in report:
                index[k]=report[k]
        if integration:
            failed.append('integration')
else:
    index['failed_steps'] = ['a group exited before its audit']
    failed.append('integration')
# A delegated check can take hours. Preserve the completed joined run
# and explicitly list any drivers which have yet to produce evidence.
pending = [g['group'] for g in groups if g['group'] not in adapters
           and (Path(g['group'])/'check.sh').is_file()]
index.update(groups=results, failed_groups=failed, pending_groups=pending)
Path('lead-evidence.json').write_text(json.dumps(index, indent=2)+'\n')
if lead_only:
    raise SystemExit(int(bool(failed)))
while pending:
    Path('evidence.json').write_text(json.dumps(index, indent=2)+'\n')
    name = pending[0]
    record(name, run_group(name))
    pending.pop(0)
Path('evidence.json').write_text(json.dumps(index, indent=2)+'\n')
raise SystemExit(int(bool(failed)))
