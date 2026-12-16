"""Audit waiting lines in the coordinator inventory without double counting."""
import csv
import hashlib
import json
import re
from collections import Counter
from pathlib import Path


def audit():
    lengths = {}
    partial = set()
    ledgers = sorted(Path().glob('*/coverage.csv'))
    if Path('paint/coverage.csv') not in ledgers:
        ledgers.append(Path('coverage.csv'))
    for path in ledgers:
        with path.open(newline='') as stream:
            for row in csv.DictReader(stream):
                key = row['rust_path']
                if row['status'] == 'partial':
                    partial.add(key)
                assert key not in lengths, (path, key)
                lengths[key] = int(row['rust_lines'])
    # Consumers can overlap. Keep their published per-path counts separate
    # from the engine ledgers and count each path only once in the total.
    requests = json.loads(Path('oracle/consumers.json').read_text())
    incoming = {}
    for paths in requests.values():
        for key, size in paths.items():
            assert key not in lengths and incoming.setdefault(key, size) == size
    counts = Counter()
    seen = set()
    rows = set()
    prior = sum(lengths.values())
    with Path('SEAMS.tsv').open(newline='') as stream:
        table = csv.DictReader(stream, delimiter='\t')
        assert table.fieldnames == ['seam','kind','rows waiting','lines waiting','state']
        for entry in table:
            name = entry['seam']
            assert name and name not in seen, name
            assert entry['kind'] in {'storage','payload','map','object','callback'}, name
            assert entry['state'] in {'open','published','adopted'}, name
            seen.add(name)
            counts[entry['state']] += 1
            targets = entry['rows waiting'].split(',')
            assert len(targets) == len(set(targets)), name
            if name in requests:
                assert set(targets) == requests[name].keys()
                size = sum(requests[name].values())
            else:
                rows.update(targets)
                size = sum(lengths[key] for key in targets)
            assert int(entry['lines waiting']) == size <= prior, (name, size, prior)
            prior = size
    assert requests.keys() <= seen
    assert rows == partial, sorted(rows ^ partial)
    return dict(interfaces=len(seen), states=dict(counts), paths=len(rows),
                consumer_paths=len(incoming), consumer_lines=sum(incoming.values()),
                rust_lines=sum(lengths[key] for key in rows))


def shared_results():
    root = Path('shared')
    report = json.loads((root / 'evidence.json').read_text())
    assert report['mode'] == 'seams' and report['passed']
    graph = report['combined']
    import combined
    order = []
    current = combined.assemble(combined.manifest(), order)
    assert graph['order'] == order, 'Joined input order has changed'
    assert hashlib.sha256(current.encode()).hexdigest() == graph['sha256'], 'Joined source has changed'
    import shared_sweeps
    sweeps = shared_sweeps.verify()
    assert graph['sweeps'] == sweeps
    import adopt
    imported = adopt.verify(graph['adopted'])
    modules = graph['shared']
    names = (root / 'join.list').read_text().splitlines()
    assert sorted(names) == sorted(name + '.lsrk' for name in modules)
    exports = Path('EXPORTS.md').read_text()
    with Path('mutation-survivors.tsv').open() as stream:
        known = {(r['file'], r['line'], r['was'], r['became'])
                 for r in csv.DictReader(stream, delimiter='\t')
                 if r['file'].startswith('shared/') and r['reason']}
    observed = set()
    trials = Counter()
    tests = 0
    for name, result in modules.items():
        path = root / (name + '.lsrk')
        source = path.read_text()
        assert str(path) in graph['order']
        assert result['sha256'] == hashlib.sha256(path.read_bytes()).hexdigest(), path
        test = root / (name + '_test.lsrk')
        assert result['test_sha256'] == hashlib.sha256(test.read_bytes()).hexdigest(), test
        assert result['tests'] == result['wasm_tests'] > 0
        tests += result['tests']
        missing = [symbol for symbol in re.findall(r'^pub (?:record|fn) (\w+)', source, re.M)
                   if symbol not in exports]
        assert not missing, (name, missing)
        with (root / (name + '-mutations.tsv')).open() as stream:
            rows = list(csv.DictReader(stream, delimiter='\t', quoting=csv.QUOTE_NONE))
        assert rows, name
        for row in rows:
            assert row['file'] == str(path)
            assert source.splitlines()[int(row['line']) - 1].strip() == row['source'], row
            status = row['result']
            assert status in ('refused', 'SURVIVED'), row
            trials[status] += 1
            if status == 'SURVIVED':
                observed.add((row['file'], row['line'], row['was'], row['became']))
    assert observed == known, observed ^ known
    return dict(modules=len(names), tests_per_target=tests, provider_tests_per_target=imported, mutations=dict(trials), sweeps=sweeps)


if __name__ == '__main__':
    print(json.dumps(dict(waiting=audit(), shared=shared_results()), indent=2))
