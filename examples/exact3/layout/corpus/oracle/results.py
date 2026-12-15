"""Cross-check the final crate reports and print the observed replay totals."""
import csv
import hashlib
import json
from pathlib import Path
from scope import coverage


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
    audit_groups(groups, joined, root)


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
    for row in table('mutation-survivors.tsv'):
        match = survivors.pop((row['file'], int(row['line'])))
        assert match['was'] in row['was'] and match['became'] in row['became'] and row['reason'].strip()
    assert not survivors, survivors
    print('| Total |', ' | '.join(f'{n:,}' for n in totals), '|')


if __name__ == '__main__':
    report()
