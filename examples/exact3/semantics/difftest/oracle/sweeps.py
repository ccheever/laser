"""Reuse only witnessed failures of the exact fixed replay that just passed."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess as sp

ROOT = Path(__file__).resolve().parents[1]
ORACLE = ROOT / 'oracle'


def digest(data):
    return hashlib.sha256(data).hexdigest()


def hashes(paths):
    return {str(p.relative_to(ROOT)): digest(p.read_bytes()) for p in sorted(set(paths))}


def imports(source):
    seen = {}
    pending = [source]
    while pending:
        path = pending.pop()
        if path.name in seen:
            continue
        data = path.read_bytes()
        seen[path.name] = digest(data)
        for name in re.findall(rb'^from "([^"]+)" import ', data, re.M):
            pending.append(path.parent / name.decode())
    return seen


def runner(group, unit):
    paths = [ORACLE / f for f in ('sweeps.py', 'test_report.py', 'wasm.js')]
    if group == 'lead':
        vector = 'rng.tsv' if unit == 'rng' else unit + '.json'
        paths += [ROOT / 'check.sh', ROOT / 'lead' / (unit + '.lsrk')]
        paths += [ORACLE / f for f in ('assemble.py', 'replay.py', 'check.py', vector)]
        paths += [ORACLE / {'state_path': 'state_edges.lsrk', 'census': 'census_edges.lsrk'}.get(unit, unit + '_replay.lsrk')]
    elif group == 'compare':
        local = ROOT / group / 'oracle'
        paths += [ROOT / group / 'check.sh', ROOT / group / (unit + '.lsrk')]
        paths += [local / f for f in ('check.py', 'stage.py', 'replay.py', 'harvest.py', 'responses.py', unit + '.hex')]
        paths += [local / (unit + '_replay.lsrk')]
        if unit == 'corpus':
            paths.append(local / 'directory_replay.lsrk')
    else:
        folder = ROOT / group
        paths += [ORACLE / f for f in ('group.py', 'seams.py', 'interface.py', 'replies.py', 'rustlib.py')]
        paths += [folder / f for f in ('check.sh', 'order', 'oracle/spec.py', 'oracle/vectors.txt')]
        paths += [folder / f for f in (folder / 'order').read_text().split()]
        if (folder / 'imports').exists():
            paths.append(folder / 'imports')
        paths.extend((folder / 'oracle').glob('*.js'))
        paths.extend((folder / 'oracle').glob('*.lsrk'))
    return hashes(paths)


def sweep(group, unit, replay, changes, *, first=False):
    # The caller already passed the unmodified replay in Wasm and three test arms.
    original = replay.read_text()
    pairs = [list(pair) for pair in changes]
    assert 0 < len(pairs) <= 40
    for old, new in pairs:
        assert old != new and old in original and (first or original.count(old) == 1), old
    inputs = dict(compiler=os.environ['K_PIN'], exact3=os.environ['EXACT3_PIN'],
                  scripts_and_vectors=runner(group, unit), staged=imports(replay), faults=pairs)
    record = ORACLE / 'seeded' / (group + '-' + unit + '.json' if group != unit else group + '.json')
    refresh = os.environ.get('DT_REFRESH_SWEEPS') == '1'
    if record.exists() and not refresh:
        saved = json.loads(record.read_text())
        if saved['inputs'] == inputs:
            witnesses = saved['failures']
            assert len(witnesses) == len(pairs)
            assert all(re.fullmatch(r'laser_test_dt_\w+ status=\d+ result=\d+', w) for w in witnesses)
            assert saved['sha256'] == digest(json.dumps([inputs, witnesses], sort_keys=True).encode())
            print(record.stem, 'verified', len(pairs), 'saved refusals', flush=True)
            return pairs
    mutant = replay.with_name('mutant.lsrk')
    wasm = mutant.with_suffix('.wasm')
    witnesses = []
    for old, new in pairs:
        mutant.write_text(original.replace(old, new, 1))
        meta = sp.check_output([os.environ['LASER'], 'build', mutant, '--target=wasm32',
                                '--release', '--lean', '-o', wasm, '--json'], timeout=600)
        result = json.loads(meta)
        assert result['ok'] and result['verification_mode'] == 'lean4'
        proc = sp.run(['node', ORACLE / 'wasm.js', wasm], capture_output=True, text=True, timeout=90)
        failure = re.search(r'^Error: (laser_test_dt_\w+ status=\d+ result=\d+)$', proc.stderr, re.M)
        if proc.returncode != 1 or not failure:
            raise RuntimeError((record.stem, old, new, proc.returncode, proc.stderr[-800:]))
        witnesses.append(failure[1])
    if refresh:
        record.parent.mkdir(exist_ok=True)
        data = dict(inputs=inputs, failures=witnesses,
                    sha256=digest(json.dumps([inputs, witnesses], sort_keys=True).encode()))
        record.write_text(json.dumps(data, indent=2) + '\n')
    print(record.stem, 'ran', len(pairs), 'fresh refusals', flush=True)
    return pairs
