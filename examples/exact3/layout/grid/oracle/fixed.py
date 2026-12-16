"""Reuse only previously measured, input-matched fixed K fault results.

The provider runners live in scratch. Gate only their repeated fault loops.
Every ordinary Rust harvest, K test arm, integration and ABI check still runs.
"""
import ast
import hashlib
import json
from pathlib import Path

INDEX = Path('oracle/fixed-inputs.json')
UNIT = ['vendor/layout/unit/types.lsrk', 'vendor/layout/unit/lib.lsrk']
API = ['vendor/layout/api/shared.lsrk', *UNIT]
CORE = ['vendor/layout/api/core/' + s + '.lsrk' for s in ('types', 'ratio', 'host', 'budget')]
LENGTHS = ['vendor/layout/api/lengths/' + s + '.lsrk'
           for s in ('core_power', 'percentage', 'calculation', 'resolve')]
LAYOUT = API + CORE + LENGTHS + ['vendor/layout/api/lengths/style_forms.lsrk',
                                 'vendor/layout/api/views/scroll.lsrk']


def sha(data):
    return hashlib.sha256(data).hexdigest()


def fingerprint(value):
    return sha(json.dumps(value, sort_keys=True, separators=(',', ':')).encode())


def definitions(path, names):
    # Only these functions enter the fixed replay. Changes to the benchmark
    # driver or the other check.sh subcommands do not change its program.
    source = Path(path).read_text()
    found = {n.name: ast.get_source_segment(source, n) for n in ast.parse(source).body
             if isinstance(n, ast.FunctionDef) and n.name in names}
    assert set(found) == set(names)
    return fingerprint(found)


def inputs(name):
    group = Path(name)
    files = {'shared.lsrk', 'oracle/test_entries.py'}
    parts = {}
    def include(folder):
        sources = Path(folder, 'SOURCES')
        files.add(str(sources))
        files.update(str(Path(folder, s)) for s in sources.read_text().split())

    if name == 'names':
        files.update(str(p) for p in group.glob('*.lsrk') if p.name != 'owner.lsrk')
        files.update(['oracle/' + s for s in ('vectors.tsv', 'mutations.tsv', 'private.lsrk',
                                              'replay.py', 'harvest.rs')])
        files.update(str(p) for p in Path('vendor/base').rglob('*.lsrk'))
        parts['oracle/check.py:fixed'] = definitions('oracle/check.py',
            ['run', 'source', 'harvest', 'differentials', 'mutations'])
    else:
        include(group)
        files.add(str(group/'check.sh'))
        # Include private cases, generators and imported test tools. Reports
        # and elapsed times are outputs. Do not use them as input keys.
        for p in (group/'oracle').rglob('*'):
            if p.is_file() and p.suffix in ('.py', '.rs', '.js', '.mjs', '.lsrk', '.gz', '.tsv', '.txt', '.c'):
                if 'kmutate' not in p.name and 'linux' not in p.parts:
                    files.add(str(p))
        funcs = ['validate_staged_tests']
        if name == 'tracks':
            files.update(API + CORE + LENGTHS)
            files.add('oracle/arena_stage.py')
        elif name == 'sizing':
            files.update(UNIT + ['tracks/math.lsrk', 'tracks/stages.lsrk'])
            funcs += ['sizing_fixture', 'track_inputs']
        elif name == 'place':
            files.update(['place/owner.lsrk', 'shared/coverage.lsrk', 'shared/lookup.lsrk',
                          'oracle/arena_replay.py', 'oracle/table.js'])
        else:
            files.add('oracle/replay.py')
            funcs += ['sources', 'audit_join']
            if name in ('patch', 'simple'):
                files.update(API)
                if name == 'patch':
                    files.update(['support/columns.lsrk', 'lane_updates/policy.lsrk'])
                    funcs.append('patch_source')
            else:
                files.update(LAYOUT)
                funcs.append('production')
                if name != 'geometry':
                    include('geometry')
                if name in ('lanes', 'support'):
                    funcs += ['local_helpers', 'module_source']
                if name == 'lanes':
                    include('place')
                if name == 'position':
                    funcs.append('position_source')
                if name == 'lane_updates':
                    funcs.append('update_source')
                    files.update(['lanes/packing.lsrk', 'lanes/rules.lsrk'])
        parts['oracle/groups.py:fixed'] = definitions('oracle/groups.py', funcs)
        parts['oracle/check.py:run'] = definitions('oracle/check.py', ['run'])
    return {**parts, **{p: sha(Path(p).read_bytes()) for p in sorted(files)}}


def results(name, data):
    group = data if name == 'names' else data['group_evidence'][name]
    out = {'fixed': group['rung2']['rejected']}
    if name == 'geometry':
        out['wasm'] = group['full']['rung2']['refused']
    if name == 'place':
        out['retirement'] = group['retirement']['rejected']
        out['boundary'] = group['fixtures']['audit_controls']
    return out


def record(name, data):
    rows = results(name, data)
    return dict(inputs=inputs(name), outcomes=fingerprint(rows), faults=sum(map(len, rows.values())))


def manifest(data):
    names = ['names', *data['group_evidence']]
    return dict(compiler=data['compiler'], rust=data['rust'], rustc=data['rustc'], host=data['host'],
                groups={name: record(name, data) for name in names})


def verify(data):
    expected = json.loads(INDEX.read_text())
    actual = manifest(data)
    for key in ('compiler', 'rust', 'rustc', 'host'):
        if actual[key] != expected[key]:
            raise ValueError('fixed fault pin changed: ' + key)
    if set(actual['groups']) != set(expected['groups']):
        raise ValueError('fixed fault inventory changed')
    for name, count in data.get('fixed_reused', {}).items():
        if name not in expected['groups'] or count != expected['groups'][name]['faults']:
            raise ValueError(f'{name}: incorrect reused fault count')
    for name, entry in actual['groups'].items():
        saved = expected['groups'][name]
        if saved != entry:
            paths = set(saved['inputs']) | set(entry['inputs'])
            changed = [p for p in sorted(paths) if saved['inputs'].get(p) != entry['inputs'].get(p)]
            raise ValueError(f'{name} fixed fault inputs changed: {changed or ["outcomes"]}')
    return expected


def replace_section(script, start, stop, replacement):
    s = script.read_text()
    assert s.count(start) == 1, (script, start)
    i = s.index(start)
    j = s.index(stop, i)
    s = s[:i] + replacement + s[j:]
    compile(s, str(script), 'exec')
    script.write_text(s)


def stage(folder, name, rows):
    """Select the recorded branch in a disposable provider runner only."""
    assert folder.is_absolute() and folder.resolve() != Path(name).resolve()
    oracle = folder / 'oracle'
    script = oracle / ('check.py' if name in ('tracks', 'sizing', 'place') else 'suite.py')
    if name == 'sizing':
        # One worker per group, including when both group workers have misses.
        s = script.read_text().replace('ThreadPoolExecutor(max_workers=3)', 'ThreadPoolExecutor(max_workers=1)')
        script.write_text(s)
    if rows is None:
        return
    saved = repr(rows['fixed'])
    if name == 'place':
        replace_section(script, "    for row in Path('oracle/mutations.tsv')", '    from integrated import',
                        "    evidence['rung2']['rejected']=" + saved + '\n')
        replace_section(oracle/'stock/check_stock.py', '    results = {}\n    for name, old, new, domain',
                        '\n\ndef main():', '    return ' + repr(rows['boundary']) + '\n')
        replace_section(oracle/'stock/run.py', '    invoke("stock/mutations.py"', '    assert len(rows) == 5',
                        '    rows = ' + repr(rows['retirement']) + '\n')
    elif name == 'sizing':
        replace_section(script, 'def mutations(prefix,suite):', '\ndef build():',
                        'def mutations(prefix,suite):\n    return ' + saved + '\n')
    else:
        stop = '    evidence["rung2"]' if name == 'tracks' else "    evidence['rung2']"
        replace_section(script, '    rejected=[]\n', stop, '    rejected=' + saved + '\n')
        if name == 'geometry':
            replace_section(oracle/'full/check.py', '    import mutants\n', '    dst=overlay(False)',
                            '    e["rung2"]["refused"]=' + repr(rows['wasm']) + '\n')
    print('Verified fixed fault results', name, sum(map(len, rows.values())), flush=True)


def limit(name, keys):
    """Count seeds against the files actually joined, including shared math."""
    from collections import Counter
    base = Path('.') if name == 'names' else Path(name)
    files = {p: Path(p).read_text() for p in keys if p.endswith('.lsrk')}
    counts = Counter()
    tables = [base/'oracle/mutations.tsv']
    if name == 'geometry':
        tables.append(base/'oracle/full/mutations.tsv')
    for table in tables:
        for row in table.read_text().splitlines():
            pattern = row.split('\t')[-2].replace(r'\t', '\t').replace(r'\n', '\n')
            matches = [p for p, text in files.items() if pattern in text]
            if not matches:
                raise ValueError(f'cannot locate fixed fault in {table}: {pattern}')
            counts.update(matches)
    if name == 'place':
        counts.update({'place/owner.lsrk': 5, 'place/lines.lsrk': 4, 'place/repeat.lsrk': 4})
    if any(n > 40 for n in counts.values()):
        raise ValueError(f'split the {name} fixed pass before running: {counts}')
    return counts


class Cache:
    def __init__(self, current):
        saved = json.loads(INDEX.read_text())
        prior = json.loads(Path('evidence.json').read_text())
        self.pins = {k: current[k] for k in ('compiler', 'rust', 'rustc', 'host')}
        if set(saved['groups']) != {'names', *prior['group_evidence']}:
            raise ValueError('fixed fault inventory changed')
        self.hits = {}
        self.groups = {}
        for name, entry in saved['groups'].items():
            rows = results(name, prior)
            if fingerprint(rows) != entry['outcomes'] or sum(map(len, rows.values())) != entry['faults']:
                raise ValueError(f'{name}: corrupt fixed results')
            fresh = inputs(name)
            self.groups[name] = fresh
            limit(name, fresh)
            if (fresh == entry['inputs'] and
                all(saved[k] == prior[k] == v for k, v in self.pins.items())):
                self.hits[name] = rows
            else:
                print('Changed fixed inputs, replaying', name, flush=True)
        self.prior = prior

    def check_replay(self, name, report):
        # A freshly harvested corpus must still be the one that was swept.
        if name not in self.hits:
            return
        old = self.prior if name == 'names' else self.prior['group_evidence'][name]
        if report['rung2'] != old['rung2']:
            raise ValueError(f'{name}: changed replay or vector digest, cannot reuse fixed results')
        if name == 'place' and report['fixtures']['sha256'] != old['fixtures']['sha256']:
            raise ValueError('place: changed stock vectors')
        if name == 'geometry' and report['full']['rung2'] != old['full']['rung2']:
            raise ValueError('geometry: changed full vectors')

    def finish(self, current):
        actual = manifest(current)
        if {n: v['inputs'] for n, v in actual['groups'].items()} != self.groups:
            raise ValueError('fixed inputs changed during the check')
        current['fixed_reused'] = {name: actual['groups'][name]['faults'] for name in self.hits}
        if self.groups.keys() != self.hits.keys():
            INDEX.write_text(json.dumps(actual, indent=2) + '\n')
        verify(current)
        print('Verified previously rejected fixed faults', sum(current['fixed_reused'].values()))
