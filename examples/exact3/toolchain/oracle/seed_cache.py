"""Reuse only the exact successful Wasm refusals from a matching replay."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil


def digest(data):
    return hashlib.sha256(data).hexdigest()


def fingerprint(root, group, work, source):
    payload = group in ('payload', 'joined')
    oracle = root/'oracle' if payload else root/group/'oracle'
    paths = {root/'oracle'/name for name in ('source.py', 'mutations.py', 'sdk.py', 'seed_cache.py')}
    paths.update((root/'vendor').rglob('*.lsrk'))
    paths.add(root/'types.lsrk')
    paths.add(root/'check.sh' if payload else root/group/'check.sh')
    if payload:
        paths.update(oracle/name for name in ('check.py', 'walk.lsrk', 'private.lsrk',
                     'replay.py', 'wasm.js', 'directories.jsonl', 'vectors.jsonl', 'seeds.json'))
    else:
        paths.update(p for p in oracle.rglob('*') if p.suffix in
                     ('.py', '.js', '.lsrk', '.jsonl', '.json', '.sh') and p.name!='case-replay.json')
    inputs = {str(p.relative_to(root)): digest(p.read_bytes()) for p in paths}
    inputs['compiler'] = os.environ['K_PIN']
    inputs['rust'] = os.environ['EXACT3_PIN']
    for tool in ('LASER', 'LASER_LEAN_CHECK'):
        inputs[tool] = digest(Path(shutil.which(os.environ[tool])).read_bytes())
    # Follow imports transitively, including the policy and trust modules
    # assembled from multiple source files. Ignore stale files left in work.
    pending = [source]
    while pending:
        text = pending.pop()
        for name in re.findall(r'^from "([^"]+)" import ', text, re.M):
            key = 'module/' + name
            if key not in inputs:
                data = (work/name).read_bytes()
                inputs[key] = digest(data)
                pending.append(data.decode())
    inputs['module/xtc.lsrk'] = digest(source.encode())
    return digest(json.dumps(inputs, sort_keys=True).encode())


def commands(rungs, count):
    builds = [c for c in rungs['1']['commands']
              if 'seed' in c or ' build fault.lsrk ' in c['command']]
    outcomes = [c for c in rungs['2']['commands'] if 'seed' in c]
    if len(builds) != count or len(outcomes) != count or not count:
        raise ValueError('incomplete mutation replay')
    for index, (build, outcome) in enumerate(zip(builds, outcomes)):
        if (build['exit'] or build.get('seed', index) != index or '--target=wasm32' not in build['command']
                or outcome['seed'] != index or not outcome['exit'] or not outcome.get('expected')):
            raise ValueError(f'invalid mutation replay at seed {index}')
    return builds, outcomes


def proof(rungs, count):
    text = json.dumps(commands(rungs, count), sort_keys=True)
    return digest(text.replace(os.environ['LASER'], '$LASER').encode())


def reuse(root, group, work, source, rungs, count):
    two = rungs['2']
    key = fingerprint(root, group, work, source)
    two['mutation_inputs_sha256'] = key
    if os.environ.get('XTC_REFRESH_SEEDS') or not two.get('wasm32'):
        return False
    # The driver now schedules small batches. Existing receipts can cross that
    # change only when both input keys, the original file and every verdict match.
    prior = json.loads((root/'oracle/seed-locks.json').read_bytes())['groups'].get(group)
    paths = [root/'evidence.json'] if group=='joined' else [
        root/group/'evidence.json', root/'oracle/rechecks'/group/'evidence.json']
    for path in paths:
        if not path.is_file():
            continue
        data = json.loads(path.read_bytes())
        old = data['rungs']['2']
        if (data['compiler'] != os.environ['K_PIN'] or data['rust'] != os.environ['EXACT3_PIN']
                or data['source_sha256'] != digest((work/'xtc.lsrk').read_bytes())
                or not old.get('wasm32') or not (data.get('passed') or old.get('passed'))):
            continue
        if old.get('mutation_inputs_sha256') == key:
            expected = old['mutation_commands_sha256']
        elif (prior and prior['inputs'] == key and prior['receipt'] == digest(path.read_bytes())
              and prior['previous_inputs'] == old.get('mutation_inputs_sha256')):
            expected = prior['commands']
        else:
            continue
        if expected != proof(data['rungs'], count):
            raise ValueError(f'{group} mutation command digest changed')
        builds, outcomes = commands(data['rungs'], count)
        rungs['1']['commands'].extend(builds)
        two['commands'].extend(outcomes)
        two['mutation_commands_sha256'] = expected
        two['cached_mutations'] = count
        print(group, count, 'saved Wasm refusals verified', flush=True)
        return True
    return False
