"""Check the local ledger against fresh shared builds and Rust executions."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import sys

from groups import coverage, joined_report


def verify(group, fresh, report=None):
    folder = Path(group)
    with Path('GROUPS.tsv').open() as f:
        spec = next(r for r in csv.DictReader(f, delimiter='\t') if r['group'] == group)
    with (folder/'coverage.csv').open() as f:
        rows = list(csv.DictReader(f))
    assert sorted(r['rust_path'] for r in rows) == sorted(spec['paths'].split(','))
    stats = coverage([dict(r, ledger=str(folder/'coverage.csv')) for r in rows])
    assert stats['by_rung'] == fresh['groups'][group]['coverage']['by_rung']
    assert not fresh['failures'] and fresh['joined']['built']
    assert fresh['compiler_pin'] == (os.environ.get('K_PIN') or os.environ['LASER_PIN'])
    assert fresh['rust_pin'] == os.environ['EXACT3_PIN']
    files = sorted(folder.rglob('*.lsrk'))
    hashes = {str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in files}
    for name, client in fresh['shared'].items():
        if any(name in r['k_paths'].split() for r in rows):
            assert client['tests'] == client['wasm_tests'] > 0
            assert client['source_sha256'] == hashlib.sha256(Path(name).read_bytes()).hexdigest()
    for row in rows:
        for name in row['k_paths'].split():
            assert Path(name).is_file(), name
        if int(row['rung']):
            assert any(name in hashes for name in row['k_paths'].split()), row
    plan = json.loads((folder/'checks.json').read_text())
    names = plan['portable']
    r2 = fresh['rung2']
    assert len(names) == len(set(names)) and set(names) <= set(r2['controls'])
    assert r2['tests'] == len(r2['vectors']) == fresh['wasm_tests']
    assert set(r2['arms']) == {'native-o3','native-asan-ubsan','pilot'}
    mutations = {key: [] for key in names}
    for path in [Path('oracle/base/mutations.tsv'), *sorted(Path('.').glob('*/oracle/mutations.tsv'))]:
        for line in path.read_text().splitlines():
            label, name, _, _ = line.split('\t')
            if label in mutations:
                assert name in r2['rejected'], name
                mutations[label].append(name)
    assert all(mutations.values())
    owners = {k: fresh[k] for k in plan['owners']}
    for info in owners.values():
        assert info['native_session'] == 'passed' and info['rejected']
        assert info['bounded']['tests'] == info['bounded']['wasm_tests'] > 0
    funcs = {name for p in files for name in
             re.findall(r'^\t?(?:pub )?fn (gs_\w+)\(', p.read_text(), re.M)}
    r3 = fresh['rung3']
    # GsSlab and the hold stack both export gs_release. Attribute each
    # probe to its own binding module before matching the K function.
    modules = {'page': 'slab', 'slots': 'directory', 'ties': 'ties', 'holds': 'holds'}
    bindings = {'store'} | {modules[k] for k in owners}
    if group == 'store':
        bindings.update(('schema', 'history'))
    entries = [name for name in r3['bypass']['rejected']
               if name.partition('.')[0] in bindings and name.partition('.')[2] in funcs]
    if stats['by_rung']['3']['files']:
        assert entries and r3['release_check'] == 'passed'
        assert all(c['passed'] and not c['failed'] for c in r3['tests'].values())
    result = {key: fresh[key] for key in ('compiler_pin', 'rust_pin', 'rustc', 'host', 'failures', 'base_snapshots')}
    result.update(group=group, command='./check.sh', coverage=stats, sources=hashes,
                  scope='Only operations named in coverage.csv. Lean and Rust suite totals cover the shared build.',
                  rung1=fresh['rung1'], joined=fresh['joined'], owners=owners, shared=fresh['shared'],
                  rung2=dict(vectors={k:r2['vectors'][k] for k in names}, arms=r2['arms'],
                             controls=names, wasm_exports=['test_gs_'+k for k in names],
                             rejected=mutations),
                  rung3=dict(tests=r3['tests'], release_check=r3['release_check'],
                             rejected_bypasses=entries, shared_generated=r3['generated']),
                  commands=fresh['commands'])
    if group == 'base':
        cases = json.loads((folder/'tools-evidence.json').read_text())
        for key in ('compiler_pin', 'rust_pin', 'source_sha256'):
            assert cases[key] == fresh[key]
        assert cases['passed'] == len(cases['cases']) > 0
        assert cases['omissions'] == sum(len(v['rejected']) for v in cases['cases'].values())
        result['rung3']['tools'] = {k: cases[k] for k in ('passed', 'omissions', 'test_sha256')}
    if (folder/'oracle/cases.tsv').exists():
        from cases import replay
        results = fresh.get('verified_cases', {}).get(group)
        if results is None:
            # The independent store check calls verify again after its
            # staged workspace has passed the complete root suite.
            root = Path(os.environ['LANE_ROOT'])/'scratch/store-joined-check'
            results = replay(folder, report or root/'combined.json')
        else:
            print(group, 'reused unchanged case results from this local build')
        result['rung3']['case_replay'] = results
        print(group, results['passed'], 'stock and adapted cases,', results['omissions'], 'omissions')
    print(group, len(rows), 'paths,', len(names), 'families,', len(entries), 'bypasses')
    destination = joined_report(group) if report else folder/'evidence.json'
    destination.parent.mkdir(exist_ok=True, parents=True)
    destination.write_text(json.dumps(result, indent=2)+'\n')


if __name__ == '__main__':
    verify(sys.argv[1], json.loads(Path(sys.argv[2]).read_text()), Path(sys.argv[2]))
