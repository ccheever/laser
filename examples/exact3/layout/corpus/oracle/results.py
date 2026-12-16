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
    assert joined['mode'] == ['full'] and not joined['failures'], joined['failures']
    assert joined['checks'] == {g: 0 for g in joined['groups'] if g != 'frames'}
    assert joined['shared']['shared_sha256'] == hashlib.sha256(Path('shared.lsrk').read_bytes()).hexdigest()
    records = joined['shared']
    assert len(records['records']) == len(records['owners']) == 34
    assert records['fields'] == 195
    assert sum(path == 'shared.lsrk' for path in records['owners'].values()) == 28
    assert all(('pub record ' + name + ':') in Path(path).read_text()
               for name, path in records['owners'].items())
    owner = json.loads(Path('shared/owner-imports.json').read_text())
    assert owner['compiler_pin']==joined['compiler_pin'] and owner['exact3_pin']==joined['exact3_pin']
    assert owner['accepted']['shared.lsrk']['fields']==159
    assert set(owner['accepted']).isdisjoint(owner['refused'])
    published = {**owner['accepted'], **owner['refused']}
    assert {n:p for p,r in published.items() for n in r['records']}==records['owners']
    assert sum(v['fields'] for v in published.values())==records['fields']
    for path in published:
        assert owner['sources'][path]==hashlib.sha256(Path(path).read_bytes()).hexdigest()
    root = json.loads(Path('evidence.json').read_text())
    assert owner['compiler_sha256']==root['compiler_sha256']
    stage = root['rung3']
    replies = stage['inline_replies']
    assert replies['entries']==len(replies['refused'])==len(replies['tags'])==stage['inline']['producers']+4
    assert set(replies['refused'])==set(replies['tags'])
    assert set(stage['debug_inline']['refused_bypasses'])=={'cases','digest','compare','layout'}
    assert stage['matched'] and stage['debug_inline']['stock']==stage['debug_inline']['adapter']
    for suite in ('corpus','parity','debug_inline'):
        stock, adapter = (stage[suite][k] for k in ('stock','adapter'))
        assert stock['failures']==adapter['failures']
        for result in (stock, adapter):
            assert result['passed']>0 and result['failed']==len(result['failures'])
            assert result['exit']==(101 if result['failed'] else 0)
    assert joined['lead_suite_exit'] == (0 if stage['passed'] and not stage['debug_inline']['adapter']['exit'] else 3)
    check_interfaces(check=True)
    audit_pins(joined)
    audit_groups(groups, joined, root)


def samples(base):
    # A later per-file sweep replaces that file's two-fault sample.
    # Check both publications before excluding any superseded rows.
    first = base / 'oracle/mutation-sample.tsv'
    sweeps = sorted((base / 'oracle/sweeps').glob('*.tsv'))
    replaced = set()
    if sweeps:
        baseline = json.loads(first.with_suffix('.json').read_text())['inputs']
        assert hashlib.sha256(first.read_bytes()).hexdigest() == baseline['oracle/mutation-sample.tsv']
    for file in sweeps:
        source = base / (file.stem + '.lsrk')
        saved = json.loads(file.with_suffix('.json').read_text())
        for path in (source, file):
            assert hashlib.sha256(path.read_bytes()).hexdigest() == saved['inputs'][str(path)], path
        with file.open(newline='') as stream:
            rows = list(csv.DictReader(stream, delimiter='\t', quoting=csv.QUOTE_NONE))
        assert len(rows) == saved['sampled'] > 0
        assert sum(row['result'] == 'refused' for row in rows) == saved['refused']
        for row in rows:
            assert row['file'] == source.name
            row['file'] = str(source)
            yield row
        replaced.add(source)
    with first.open(newline='') as stream:
        for row in csv.DictReader(stream, delimiter='\t', quoting=csv.QUOTE_NONE):
            if len(Path(row['file']).parts) == 1:
                row['file'] = str(base / row['file'])
            source = Path(row['file'])
            if source in replaced:
                continue
            if sweeps:
                assert hashlib.sha256(source.read_bytes()).hexdigest() == baseline[source.name], source
            yield row


def survivor_key(row):
    # Two distinct mutations on a single line can both be equivalent.
    return row['file'], int(row['line']), row['was'], row['became']


def audit_pins(joined):
    # Recorded sweeps stay on their publication compiler. Accept one
    # only while the implementation and its sibling tests still match.
    pins = table('mutation-pins.tsv')
    releases = {row['module']: row for row in table('shared/gates.tsv')}
    seen = {}
    for base in [Path('.'), *(p.parent.parent for p in Path('.').glob('*/oracle/mutation-sample.tsv'))]:
        for row in samples(base):
            counts = seen.setdefault(row['file'], [0, 0])
            counts[0] += int(row['result'] == 'refused')
            counts[1] += 1
    for file in Path('shared/audit').glob('*.tsv'):
        for row in table(file):
            counts = seen.setdefault(row['file'], [0, 0])
            counts[0] += int(row['result'] == 'refused')
            counts[1] += 1
    for pin in pins:
        path = Path(pin['file'])
        assert hashlib.sha256(path.read_bytes()).hexdigest() == pin['source sha256'], path
        assert len(bytes.fromhex(pin['compiler'])) == 20, path
        assert seen.pop(str(path)) == [int(pin['refused']), int(pin['tried'])], path
        if path.parent == Path('shared'):
            release = releases.pop(path.stem)
            assert pin['compiler'] == release['compiler']
            assert len(bytes.fromhex(release['publication commit'])) == 20
            test = path.parent / 'tests' / path.name
            assert hashlib.sha256(test.read_bytes()).hexdigest() == release['test sha256'], test
            assert joined['seams']['sources'][str(path)] == pin['source sha256'], path
    assert not releases, releases
    assert not seen, seen
    for name, sample in json.loads(Path('shared/audit/inputs.json').read_text()).items():
        rows = table(Path('shared/audit') / (name+'.tsv'))
        assert sample['compiler']==next(p['compiler'] for p in pins if p['file']==f'shared/{name}.lsrk')
        assert len(bytes.fromhex(sample['binary']))==32
        if (sample['compiler'], sample['binary'])!=(joined['compiler_pin'], joined['seams']['compiler_sha256']):
            print('Historical only, no cached refusals on this compiler:', name)
        assert 0<sample['jobs']<=2 and 0<len(rows)==sample['maximum']<=40
        assert sum(row['result']=='refused' for row in rows)==sample['fast_refused']
        for path, digest in sample['inputs'].items():
            assert hashlib.sha256(Path(path).read_bytes()).hexdigest()==digest, path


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
    for key in ('compiler_pin', 'exact3_pin'):
        assert last[key] == last['seams'][key] == joined[key] == proof[key]
    for key in ('native', 'wasm32', 'coverage'):
        assert last[key] == joined[key]
    assert last['seams'] == proof
    for path, digest in proof['sources'].items():
        assert hashlib.sha256(Path(path).read_bytes()).hexdigest() == digest, path
    test = proof['replay']
    assert test['arms'] == ['native-o3', 'native-asan-ubsan', 'pilot']
    assert test['failed'] == 0 and test['passed'] == proof['wasm_tests'] > 0
    assert int(gates[-1]['sibling tests per target']) == test['passed']
    samples = refused = 0
    for gate in gates:
        module = gate['module']
        assert len(bytes.fromhex(gate['joined sha256'])) == 32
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
                survivors[survivor_key(row)] = row
        assert count == int(gate['mutations refused'])
        refused += count
        samples += len(audit)
    return [test['passed'], proof['wasm_tests'], 0, refused, samples]


def audit_providers(joined, root):
    proof = json.loads(Path('providers.json').read_text())
    for name in ('compiler_pin', 'exact3_pin'):
        assert proof[name] == joined[name]
    assert proof['compiler_sha256'] == root['compiler_sha256']
    vendor = Path('vendor/layout/api/shared')
    expected = {'shared.lsrk', 'shared/jobs.lsrk', 'engine/engine.lsrk', 'oracle/providers.lsrk'}
    expected.update(str(vendor / (stem + '.lsrk'))
                    for stem in ('frames', 'solvers', 'layout_job', 'layout_walk'))
    assert set(proof['sources']) == expected
    for source, digest in proof['sources'].items():
        assert hashlib.sha256(Path(source).read_bytes()).hexdigest() == digest, source
    for target in ('native', 'wasm32'):
        result = proof[target]
        assert result['approved'] > 0 and result['approved'] + result['residual'] == result['total']
    replay = proof['replay']
    assert replay['arms'] == ['native-o3', 'native-asan-ubsan', 'pilot']
    assert replay['failed'] == 0 and replay['passed'] == proof['wasm_tests'] == 2
    return [replay['passed'], proof['wasm_tests'], 0, 0, 0]


def audit_groups(groups, joined, root):
    totals = [0] * 5
    survivors = {}
    print('| Group | Per K arm | Wasm | Targeted faults caught | Historical sample caught | Sample tried |')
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
        if name == 'generator':
            result = proof['differential']
            assert result['families'] == [1000] * 19 and result['labels'] == 19000
            assert result['variety'] == 84
            assert result['population_sets'] == result['wasm_population_sets'] == 28
            assert result['bypass_refused']
            assert set(result['population_refused']) == {'variety-skip', 'variety-replace', 'labels-skip'}
        if name == 'blocks':
            result = proof['differential']
            assert {'viewport', 'minimum', 'scroll'} <= set(result['bypass_refused'])
            assert len(result['offline']) == 42 and result['templates'] == 1810
            assert result['offsets'] == {'known': 625000, 'unknown': 375000}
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
        if name=='inline':
            from seeded import selector_proof
            assert proof['selection_tests']==3
            mutations = {**mutations, **selector_proof()}
        if name=='computed':
            stats, cases=mutations['stats'], mutations['cases']
            assert stats['arms']==tests[0]['arms'] and stats['passed']==0
            assert stats['failed']==len(cases)>0
            assert len({v['entry'] for v in cases.values()})==len(cases)
            assert all(v['witness'] and v['was']!=v['became'] for v in cases.values())
            targeted=len(cases)
        else:
            assert mutations and all(change['failed'] > 0 for change in mutations.values()), name
            targeted=len(mutations)
        sample_rows = list(samples(base))
        files = set()
        refused = 0
        for row in sample_rows:
            path = Path(row['file'])
            files.add(path)
            line = int(row['line'])
            assert path.read_text().splitlines()[line-1].strip() == row['source'].strip(), (path, line)
            if row['result'] == 'refused':
                refused += 1
            else:
                assert row['result'] == 'SURVIVED', row
                survivors[survivor_key(row)] = row
        assert files == set(Path(name).glob('*.lsrk')), name
        counts = [sum(t['passed'] for t in tests), wasm, targeted, refused, len(sample_rows)]
        totals = [a + b for a, b in zip(totals, counts)]
        print('|', name, '|', ' | '.join(map(str, counts)), '|')
    shared = audit_shared(joined, survivors)
    totals = [a + b for a, b in zip(totals, shared)]
    print('| shared |', ' | '.join(map(str, shared)), '|')
    providers = audit_providers(joined, root)
    totals = [a + b for a, b in zip(totals, providers)]
    print('| layout API borrower |', ' | '.join(map(str, providers)), '|')
    for row in table('mutation-survivors.tsv'):
        survivors.pop(survivor_key(row))
        assert row['reason'].strip()
    assert not survivors, survivors
    print('| Total |', ' | '.join(f'{n:,}' for n in totals), '|')


if __name__ == '__main__':
    report()
