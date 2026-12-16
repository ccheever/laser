"""Check recorded samples or test changed inputs, starting with Wasm vectors."""
import csv
import hashlib
import json
import os
import shlex
from pathlib import Path
import re
import shutil
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[2]/'oracle'))
from group_runner import clean, evidence, failures, oracle, repo, run, work
from samples import digest

records = oracle/'recorded'


def stage(module, directory):
    if directory.exists():
        shutil.rmtree(directory)
    directory.mkdir(exist_ok=True, parents=True)
    # The staged closure includes the actual vendored modules, including
    # the joined plan scan. Unrelated CLI groups do not affect this key.
    files = {}
    names = [module+'_test.lsrk']
    while names:
        name = names.pop()
        if name in files:
            continue
        path = work/name
        files[name] = digest(path)
        names.extend(re.findall(r'^\s*from "([^"]+)" import ', path.read_text(), re.M))
        shutil.copyfile(path, directory/name)
    assert module+'.lsrk' in files
    runner = 'arena_wasm.py' if 'manifest_tools.lsrk' in files else 'wasm.py'
    for src in {oracle/'audit_full.py', oracle/'wasm.py', oracle/runner, repo.parent/'shared/oracle/wasm.js'}:
        shutil.copyfile(src, directory/src.name)
        files[src.name] = digest(src)
    vectors = {
        'faces': ('faces','values'),
        'projections': ('manifest_value','projection','mcp','web'),
        'effects': ('effects',),
        'reader': ('face_read',),
        'manifest': ('agent_manifest','routes','schema','tool_schema'),
    }
    vector, = [k+'.tsv' for k,modules in vectors.items() if module in modules]
    files[vector] = digest(oracle/vector)
    files.update(compiler=evidence['compiler_pin'], exact3=evidence['exact3_pin'])
    files['kmutate'] = digest(Path(shutil.which('kmutate')))
    files['command'] = clean(shlex.join(commands(module,runner,str(work/(module+"-audit.tsv")))))
    return dict(sorted(files.items())), runner


def fingerprint(inputs):
    return hashlib.sha256(json.dumps(inputs,sort_keys=True).encode()).hexdigest()


def commands(module, runner, table):
    env = 'if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh" || exit 1; fi; '
    fast = env+'python3 '+runner+' '+module
    # Also cover the fast stage if it timed out or this is the clean control.
    full = fast+' && python3 audit_full.py '+module
    return ['kmutate', module+'.lsrk', '--root', '.', '--jobs', '2', '--max', '40',
            '--seed', '1', '--timeout', '180', '--out', table, '--fast', fast, '--run', full]


def recorded(module, inputs):
    force = os.environ.get('CLI_FRESH_MUTATIONS','').split(',')
    if '1' in force or module in force:
        return None
    for table in (work/(module+'-audit.tsv'), records/(module+'.tsv')):
        index = table.with_suffix('.json')
        if not index.is_file() or not table.is_file():
            continue
        prior = json.loads(index.read_text())
        if ('retained_at' in prior or 'changed_imports' in prior or
                prior.get('inputs') != inputs or prior.get('replay_sha256') != fingerprint(inputs) or
                prior.get('kmutate_sha256') != inputs['kmutate'] or
                prior.get('audit_pin') != inputs['compiler'] or
                prior.get('native_runner_sha256') != inputs['audit_full.py'] or
                prior.get('command') != inputs['command']):
            continue
        if prior['name']=='audit_'+module and prior['table_sha256']==digest(table):
            return table, dict(prior, reused=True)
    return None


def audit(module):
    from audit_gate import before_audit
    before_audit()
    directory = work/'faults'/module
    inputs,runner = stage(module,directory)
    saved = recorded(module,inputs)
    if saved:
        table,step = saved
        print('verified recorded mutations',module,flush=True)
        evidence['rungs']['2'].append(step)
    else:
        table = work/(module+'-audit.tsv')
        args = commands(module,runner,table)
        output = run(2,'audit_'+module,args,cwd=directory,exits=(0,1))
        sample = re.search(r'(\d+) possible faults, trying (\d+)',output)
        fast = re.search(r'fast command refused (\d+); the whole command ran on the other (\d+)',output)
        assert sample and fast and sum(map(int,fast.groups()))==int(sample[2]),output[-700:]
        step = evidence['rungs']['2'][-1]
        assert step['command']==inputs['command']
        step.update(inputs=inputs,replay_sha256=fingerprint(inputs),table_sha256=digest(table),possible=int(sample[1]),
                    seeded=int(sample[2]),audit_pin=evidence['compiler_pin'],
                    native_runner_sha256=inputs['audit_full.py'],
                    kmutate_sha256=inputs['kmutate'],
                    fast_refused=int(fast[1]),full_attempts=int(fast[2]))
    found = list(csv.DictReader(table.open(), delimiter='\t'))
    assert 0<len(found)==min(40,step['possible'])==step['seeded']
    assert all(r['file']==module+'.lsrk' for r in found)
    survivors = [r for r in found if r['result']=='SURVIVED']
    refused = sum(r['result']=='refused' for r in found)
    step.update(refused=refused,survivors=survivors,timeouts=[r for r in found if r['result']=='timeout'])
    if refused + len(survivors) != len(found):
        failures.append('incomplete audit '+module)
        return
    if not saved:
        table.with_suffix('.json').write_text(json.dumps(step))
    known = {tuple(r[:4]) for r in csv.reader((repo/'mutation-survivors.tsv').open(),delimiter='\t')
             if r[0]==module+'.lsrk' and r[4]}
    if known != {(r['file'],r['line'],r['was'],r['became']) for r in survivors}:
        failures.append('audit_'+module)


if __name__ == '__main__':
    for module in sys.argv[1:]:
        audit(module)
    print(failures)
    sys.exit(bool(failures))
