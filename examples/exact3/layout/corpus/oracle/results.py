"""Cross-check the final crate reports and print the observed replay totals."""
import csv
import hashlib
import json
from pathlib import Path
from scope import coverage
from interfaces import update as check_interfaces


def table(path, delimiter='\t'):
    with Path(path).open(newline='') as stream:
        return list(csv.DictReader(stream, delimiter=delimiter))


def report():
    groups = table('GROUPS.tsv')
    joined = json.loads(Path('combined.json').read_text())
    summary = coverage(groups)
    assert summary['claimed'] == summary['scope'] and summary == joined['coverage']
    assert set(joined['groups']) == {row['group'] for row in groups}
    assert joined['mode'] == ['full'] and not joined['failures']
    assert joined['checks'] == {g: 0 for g in joined['groups'] if g != 'frames'}
    assert joined['shared']['shared_sha256'] == hashlib.sha256(Path('shared.lsrk').read_bytes()).hexdigest()
    root = json.loads(Path('evidence.json').read_text())
    assert root['rung3']['matched']
    assert joined['lead_suite_exit'] == (0 if root['rung3']['passed'] else 3)
    check_interfaces(check=True)
    audit_pins(joined)
    audit_groups(groups, joined, root)


def audit_pins(joined):
    pins = table('mutation-pins.tsv')
    seen = {}
    for file in [Path('oracle/mutation-sample.tsv'), *Path('.').glob('*/oracle/mutation-sample.tsv'),
                 *Path('shared/audit').glob('*.tsv')]:
        for row in table(file):
            path = Path(row['file'])
            if len(path.parts) == 1:
                path = file.parent.parent / path
            counts = seen.setdefault(str(path), [0, 0])
            counts[0] += int(row['result'] == 'refused')
            counts[1] += 1
    for pin in pins:
        path = Path(pin['file'])
        assert hashlib.sha256(path.read_bytes()).hexdigest() == pin['source sha256'], path
        assert len(bytes.fromhex(pin['compiler'])) == 20, path
        assert seen.pop(str(path)) == [int(pin['refused']), int(pin['tried'])], path
        if path.parent == Path('shared'):
            assert pin['compiler'] == joined['compiler_pin']
    assert not seen, seen


def audit_shared(joined, survivors):
    seams = table('SEAMS.tsv')
    catalog = table('shared/catalog.tsv')
    gates = table('shared/gates.tsv')
    assert len(seams) == len(catalog) == len(gates)
    assert {r['seam'] for r in catalog} == {r['seam'] for r in seams}
    assert {p.stem for p in Path('shared').glob('*.lsrk')} == {r['module'] for r in gates}
    assert [r['module'] for r in catalog] == [r['module'] for r in gates]
    assert [int(r['lines waiting']) for r in seams] == sorted((int(r['lines waiting']) for r in seams), reverse=True)
    partial = {row['rust_path']: int(row['rust_lines'])
               for file in [Path('coverage.csv'), *Path('.').glob('*/coverage.csv')]
               for row in table(file, ',') if row['status'] == 'partial' and row['rung'] == '2'}
    waiting = set()
    for seam in seams:
        assert seam['state'] in ('adopted', 'published')
        paths = seam['rows waiting'].split(',')
        assert len(paths) == len(set(paths))
        assert sum(partial[path] for path in paths) == int(seam['lines waiting'])
        waiting.update(paths)
    assert waiting == set(partial), set(partial) ^ waiting
    proof = joined['seams']
    last = json.loads(Path('shared/joined.json').read_text())
    assert joined['sha256'] == last['sha256'] and not last['failures']
    assert last['seams']['sources'] == proof['sources']
    for path, digest in proof['sources'].items():
        assert hashlib.sha256(Path(path).read_bytes()).hexdigest() == digest, path
    test = proof['replay']
    assert test['arms'] == ['native-o3', 'native-asan-ubsan', 'pilot']
    assert test['failed'] == 0 and test['passed'] == proof['wasm_tests'] > 0
    assert int(gates[-1]['sibling tests per target']) == test['passed']
    samples = refused = 0
    for gate in gates:
        module = gate['module']
        assert gate['compiler'] == joined['compiler_pin']
        assert int(gate['native approved']) > 0 and int(gate['wasm approved']) > 0
        audit = table(Path('shared/audit') / (module + '.tsv'))
        assert len(audit) > 0
        count = 0
        for row in audit:
            path = Path(row['file'])
            assert path == Path('shared') / (module + '.lsrk')
            line = int(row['line'])
            assert path.read_text().splitlines()[line-1].strip() == row['source'].strip()
            if row['result'] == 'refused':
                count += 1
            else:
                assert row['result'] == 'SURVIVED', row
                survivors[str(path), line] = row
        assert count == int(gate['mutations refused'])
        refused += count
        samples += len(audit)
    return [test['passed'], proof['wasm_tests'], 0, refused, samples]


def audit_groups(groups, joined, root):
    totals = [0] * 5
    survivors = {}
    print('| Group | Per K arm | Wasm | Targeted faults caught | Sample caught | Sample tried |')
    print('|---|---:|---:|---:|---:|---:|')
    for item in groups:
        name = item['group']
        base = Path('.') if name == 'frames' else Path(name)
        proof = json.loads((base / 'evidence.json').read_text())
        for key in ('exact3_pin', 'compiler_pin'):
            assert proof[key] == joined[key], (name, key)
        if 'compiler_sha256' in proof:
            assert proof['compiler_sha256'] == root['compiler_sha256'], name
        for row in table(base / 'coverage.csv', ','):
            for path in row['k_paths'].split():
                assert (base / path).is_file() or Path(path).is_file(), (name, path)
        if name == 'frames':
            proof = proof['rung2']
            tests = [proof['tests'], proof['measurements']]
            wasm = proof['wasm32']
        else:
            tests = [proof['replay']]
            wasm = proof['wasm_tests']
        for result in tests:
            assert result['arms'] == ['native-o3', 'native-asan-ubsan', 'pilot']
            assert result['failed'] == 0 and result['passed'] > 0, name
        assert wasm == tests[0]['passed'], name
        mutations = proof['mutations']
        assert mutations and all(change['failed'] > 0 for change in mutations.values()), name
        samples = table(base / 'oracle/mutation-sample.tsv')
        files = set()
        refused = 0
        for row in samples:
            path = Path(row['file'])
            if len(path.parts) == 1:
                path = base / path
            files.add(path)
            line = int(row['line'])
            assert path.read_text().splitlines()[line-1].strip() == row['source'].strip(), (path, line)
            if row['result'] == 'refused':
                refused += 1
            else:
                assert row['result'] == 'SURVIVED', row
                survivors[str(path), line] = row
        assert files == set(Path(name).glob('*.lsrk')), name
        counts = [sum(t['passed'] for t in tests), wasm, len(mutations), refused, len(samples)]
        totals = [a + b for a, b in zip(totals, counts)]
        print('|', name, '|', ' | '.join(map(str, counts)), '|')
    shared = audit_shared(joined, survivors)
    totals = [a + b for a, b in zip(totals, shared)]
    print('| shared |', ' | '.join(map(str, shared)), '|')
    for row in table('mutation-survivors.tsv'):
        match = survivors.pop((row['file'], int(row['line'])))
        assert match['was'] in row['was'] and match['became'] in row['became'] and row['reason'].strip()
    assert not survivors, survivors
    print('| Total |', ' | '.join(f'{n:,}' for n in totals), '|')


if __name__ == '__main__':
    report()
