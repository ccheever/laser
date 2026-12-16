"""Replay the same generated tests for each kmutate fault under Node."""
import csv
import hashlib
import functools
import io
import subprocess
import tarfile
import json
import os
from pathlib import Path
import re
import shutil
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[2]/'oracle'))
from group_runner import clean, evidence, failures, oracle, repo, run, work
from samples import digest


@functools.lru_cache(maxsize=1)
def recorded_sources(base):
    # A coordinated merge may change unrelated vendor directories. Rebuild
    # the precise historical key instead of relabeling a sample as current.
    assert re.fullmatch('[a-f0-9]{40}',base)
    archive = subprocess.check_output(['git','archive','--format=tar',base,'vendor','agent'],
                                      cwd=repo.parent)
    with tarfile.open(fileobj=io.BytesIO(archive)) as tree:
        return {p.name:hashlib.sha256(tree.extractfile(p).read()).hexdigest()
                for p in tree if p.isfile() and p.name.endswith('.lsrk')}


def retained_sample(module, files, prior, base):
    source=recorded_sources(base)
    if source.get('agent/'+module+'.lsrk')!=files[module+'.lsrk']:
        return False
    # Retain only the original result, stamped with its own inputs. Check
    # today's actual test text, vectors, toolchain, runners and K under test.
    previous={k:v for k,v in files.items() if not k.startswith('vendor/')}
    previous.update({k:v for k,v in source.items() if k.startswith('vendor/')})
    changed=[]
    for name in files:
        if 'agent/'+name in source and previous[name]!=source['agent/'+name]:
            changed.append(name)
            previous[name]=source['agent/'+name]
    if prior.get('inputs_sha256')!=hashlib.sha256(json.dumps(previous,sort_keys=True).encode()).hexdigest():
        return False
    prior.update(retained_at=base,changed_imports=sorted(changed))
    return True


def audit(module):
    from audit_gate import before_audit
    before_audit()
    directory = work/'faults'/module
    directory.mkdir(exist_ok=True, parents=True)
    names = [module+'_test.lsrk']
    files = {}
    while names:
        name = names.pop()
        if name in files:
            continue
        path = work/name
        files[name] = digest(path)
        names.extend(re.findall(r'^from "([^"]+)" import ', path.read_text(), re.M))
        shutil.copyfile(path, directory/name)
    assert module+'.lsrk' in files
    for src in (oracle/'wasm.py', repo.parent/'shared/oracle/wasm.js'):
        shutil.copyfile(src, directory/src.name)
        files[src.name] = digest(src)
    for path in sorted((repo.parent/'vendor').rglob('*.lsrk')):
        files[str(path.relative_to(repo.parent))] = digest(path)
    for path in sorted(oracle.glob('*.tsv')):
        files[path.name] = digest(path)
    runner = 'wasm.py'
    if 'manifest_tools.lsrk' in files:
        runner = 'arena_wasm.py'
        shutil.copyfile(oracle/runner, directory/runner)
        files[runner] = digest(oracle/runner)
    table = work/(module+'-audit.tsv')
    cache = table.with_suffix('.json')
    command = ('if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
               'exec python3 '+runner+' '+module)
    args = ['kmutate', module+'.lsrk', '--root', '.', '--jobs', '2', '--max', '40',
            '--seed', '1', '--timeout', '180', '--out', table, '--run', command]
    files.update(compiler=evidence['compiler_pin'], exact3=evidence['exact3_pin'],
                 kmutate=digest(Path(shutil.which('kmutate'))), command=clean(str(args)))
    key = hashlib.sha256(json.dumps(files,sort_keys=True).encode()).hexdigest()
    prior = json.loads(cache.read_text()) if cache.exists() else {}
    base=os.getenv('CLI_AUDIT_BASE')
    if (prior and table.exists() and prior['table_sha256']==digest(table)
            and not os.getenv('CLI_FRESH_MUTATIONS')
            and (prior.get('inputs_sha256')==key or (base and retained_sample(module,files,prior,base)))):
        print('verified mutation inputs',module,flush=True)
        step = dict(prior, reused=True)
        evidence['rungs']['2'].append(step)
    else:
        output = run(2,'audit_'+module,args,cwd=directory,exits=(0,1))
        sample = re.search(r'(\d+) possible faults, trying (\d+)',output)
        assert sample and int(sample[2]) == min(40,int(sample[1])) > 0, output[-700:]
        step = evidence['rungs']['2'][-1]
        step.update(inputs_sha256=key,table_sha256=digest(table),possible=int(sample[1]),
                    seeded=int(sample[2]), audit_pin=evidence['compiler_pin'])
    found = list(csv.DictReader(table.open(), delimiter='\t'))
    survivors = [r for r in found if r['result']=='SURVIVED']
    refused = sum(r['result']=='refused' for r in found)
    step.update(refused=refused,survivors=survivors,timeouts=[r for r in found if r['result']=='timeout'])
    if refused + len(survivors) != len(found) or len(found) != step['seeded']:
        failures.append('incomplete audit '+module)
        return
    if not step.get('reused'):
        cache.write_text(json.dumps(step))
    known = {tuple(r[:4]) for r in csv.reader((repo/'mutation-survivors.tsv').open(),delimiter='\t')
             if r[0]==module+'.lsrk' and r[4]}
    if known != {(r['file'],r['line'],r['was'],r['became']) for r in survivors}:
        failures.append('audit_'+module)


if __name__ == '__main__':
    for module in sys.argv[1:]:
        audit(module)
    print(failures)
    sys.exit(bool(failures))
