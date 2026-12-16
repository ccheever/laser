"""Verify the inputs and outcomes of the current sampled mutation runs.

Older per-file records retain their original compiler pin. They are history,
not a claim that a different compiler ran those samples.
"""
import csv
import hashlib
import json
import os
from pathlib import Path


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def records(path):
    with Path(path).open() as stream:
        return list(csv.DictReader(stream, delimiter='\t'))


def inputs():
    paths = set(Path('modules').read_text().split())
    paths.update(str(p) for p in Path('vendor').rglob('*') if p.is_file())
    paths.update(['modules', 'rows.lsrk', 'check.sh', 'oracle/base.json',
                  'oracle/game.json', 'oracle/check.py', 'oracle/audit.py',
                  'oracle/wasm.mjs', 'oracle/vectors.txt', 'oracle/replay.lsrk'])
    paths.update(str(p) for p in Path('oracle').glob('ties.*'))
    return {p: digest(p) for p in sorted(paths)}


def key(row):
    return tuple(row[k] for k in ('file', 'line', 'was', 'became'))


def verify():
    cache = json.loads(Path('oracle/sweeps.json').read_text())
    pin = os.environ.get('K_PIN') or os.environ['LASER_PIN']
    assert cache['compiler'] == pin, 'mutation samples belong to another compiler'
    # The public importer is compiled in isolation. Its mutation run does
    # not consume the joined game's vectors or its vendor tree.
    client = json.loads(Path('shared/sweeps.json').read_text())
    assert client['compiler'] == pin
    files = ['collider.lsrk', 'check_collider.lsrk', 'check.sh', 'kmutate.tsv']
    assert client['inputs'] == {f: digest(Path('shared')/f) for f in files}
    trials = records('shared/kmutate.tsv')
    assert len(trials) == client['samples'] == 40
    # kmutate records line numbers but no column. Distinct operators on
    # one source line can therefore have the same printed key.
    from collections import Counter
    counts = Counter(key(r) for r in trials)
    lines = Path('shared/collider.lsrk').read_text().splitlines()
    for row in trials:
        assert row['file'] == 'collider.lsrk' and row['result'] == 'refused', row
        assert row['source'] == lines[int(row['line'])-1].strip(), row
        assert counts[key(row)] <= row['source'].count(row['was']), row
    print('shared/collider.lsrk', len(trials), 'refused')
    actual = inputs()
    assert actual == cache['inputs'], sorted(
        p for p in actual.keys() | cache['inputs'].keys()
        if actual.get(p) != cache['inputs'].get(p))
    for path, sha in cache['records'].items():
        assert digest(path) == sha, path
    pins = {row['file']: row for row in records('oracle/kmutate-pins.tsv')}
    for path, row in pins.items():
        assert row['sha256'] == actual[path], path
    equivalent = {key(r) for r in records('mutation-survivors.tsv') if r['equivalence'].strip()}
    rows = records('oracle/kmutate.tsv')
    for path in cache['files']:
        assert pins[path]['pin'] == pin, path
        trials = [r for r in rows if r['file'] == path]
        assert 0 < len(trials) == cache['files'][path] <= 40, path
        source = Path(path).read_text().splitlines()
        for trial in trials:
            assert trial['source'] == source[int(trial['line'])-1].strip(), trial
            assert trial['result'] == 'refused' or (
                trial['result'] == 'SURVIVED' and key(trial) in equivalent), trial
        survived = sum(r['result'] == 'SURVIVED' for r in trials)
        print(path, len(trials)-survived, 'refused,', survived, 'equivalent')


if __name__ == '__main__':
    verify()
