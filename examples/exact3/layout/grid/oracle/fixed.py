"""Reuse only previously measured, input-matched fixed K fault results.

The provider runners live in scratch. Gate only their repeated fault loops.
Every ordinary Rust harvest, K test arm, integration and ABI check still runs.
"""
import ast
import hashlib
import json
from collections import Counter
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


def quick_inputs():
    return {p: sha(Path(p).read_bytes()) for p in
            ('oracle/seed_probe.py', 'oracle/fixed.py', 'oracle/groups.py', 'oracle/check.py')}


def record(name, data):
    rows = results(name, data)
    entry = dict(inputs=inputs(name), outcomes=fingerprint(rows), faults=sum(map(len, rows.values())))
    if name in data.get('fixed_pending', {}):
        entry['pending'] = data['fixed_pending'][name]
    if name in data.get('fixed_fast', []):
        entry['fast'] = quick_inputs()
    return entry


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
    fast = data.get('fixed_fast', [])
    if fast != sorted(name for name, entry in expected['groups'].items() if 'fast' in entry):
        raise ValueError('fixed probe inventory changed')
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


def placement_controls(oracle, rows):
    # Keep the positive boundary replay. The four boundary edits and five
    # owner retirement edits have a different corpus from the phase tests.
    replace_section(oracle/'stock/check_stock.py', '    results = {}\n    for name, old, new, domain',
                    '\n\ndef main():', '    return ' + repr(rows['boundary']) + '\n')
    replace_section(oracle/'stock/run.py', '    invoke("stock/mutations.py"', '    assert len(rows) == 5',
                    '    rows = ' + repr(rows['retirement']) + '\n')


def stage(folder, name, rows, *, fast, pending=(), controls=None):
    """Select the recorded branch in a disposable provider runner only."""
    assert folder.is_absolute() and folder.resolve() != Path(name).resolve()
    oracle = folder / 'oracle'
    script = oracle / ('check.py' if name in ('tracks', 'sizing', 'place') else 'suite.py')
    if name == 'sizing':
        # One worker per group, including when both group workers have misses.
        s = script.read_text().replace('ThreadPoolExecutor(max_workers=3)', 'ThreadPoolExecutor(max_workers=1)')
        script.write_text(s)
    if rows is None:
        if controls is not None:
            assert name == 'place'
            placement_controls(oracle, controls)
        if pending:
            assert name == 'sizing'
            table = oracle/'mutations.tsv'
            lines = table.read_text().splitlines(True)
            kept = [line for line in lines if sha(line.encode()) not in pending]
            assert kept and len(kept) + len(pending) == len(lines)
            table.write_text(''.join(kept))
        if fast:
            import seed_probe
            seed_probe.install(script, name)
        return
    saved = repr(rows['fixed'])
    if name == 'place':
        replace_section(script, "    for row in Path('oracle/mutations.tsv')", '    from integrated import',
                        "    evidence['rung2']['rejected']=" + saved + '\n')
        placement_controls(oracle, rows)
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


def witnesses(name, keys):
    """Yield each fixed mutation's production file and its witness corpus."""
    base = Path('.') if name == 'names' else Path(name)
    oracle = base/'oracle'
    # Only production is edited. Private tests sometimes quote the exact
    # line, and placement attaches the owner after editing the core.
    files = {p: Path(p).read_text() for p in keys
             if p.endswith('.lsrk') and 'oracle' not in Path(p).parts and p != 'place/owner.lsrk'}

    def target(old):
        old = old.replace(r'\t', '\t').replace(r'\n', '\n')
        # Placement indents anchors relative to the beginning of a line.
        if name == 'place' and old.startswith('\t'):
            old = '\n' + old
        paths = [p for p, code in files.items() if old in code]
        if len(paths) != 1:
            raise ValueError(f'{name}: expected one fixed target for {old!r}, found {paths}')
        return paths[0]

    trace = {'lanes':'3', 'lane_updates':'4', 'simple':'7', 'patch':'7'}
    for line in (oracle/'mutations.tsv').read_text().splitlines():
        case, *_, old, new = line.split('\t')
        assert old != new
        corpus = 'vectors.tsv'
        if name == 'place':
            corpus = 'vectors.txt'
        elif name == 'sizing':
            if case.startswith('fraction_'):
                corpus = 'fractional.tsv'
            elif case.startswith('axis_'):
                corpus = 'traces.tsv'
            else:
                corpus = 'private.lsrk'
        elif name == 'geometry' and case == 'missing_root':
            corpus = 'missing_root.lsrk'
        elif case == trace.get(name):
            corpus = 'phases.tsv' if name == 'lanes' else 'traces.tsv'
        yield target(old), str(oracle/corpus)
    if name == 'geometry':
        for unit in ('entry', 'codec', 'guards'):
            path = oracle/'full'/(unit+'.lsrk')
            assert str(path) in keys
            files[str(path)] = path.read_text()
        for line in (oracle/'full/mutations.tsv').read_text().splitlines():
            yield target(line.split('\t')[1]), str(oracle/'full/vectors.bin.gz')
    if name == 'place':
        stock = oracle/'stock'
        owner = Path('place/owner.lsrk').read_text()
        for line in (stock/'mutations.tsv').read_text().splitlines():
            assert owner.count(line.split('\t')[0]) == 1
            yield 'place/owner.lsrk', None
        module = ast.parse((stock/'check_stock.py').read_text())
        controls, = (n for n in module.body if isinstance(n,ast.FunctionDef) and n.name=='audit_controls')
        loop, = (n for n in controls.body if isinstance(n,ast.For))
        for _, old, _, _ in ast.literal_eval(loop.iter):
            yield target(old), str(stock/'limits.lsrk')


def limit(name, keys):
    counts = Counter(path for path, _ in witnesses(name, keys))
    if any(n > 40 for n in counts.values()):
        raise ValueError(f'split the {name} fixed pass before running: {counts}')
    return counts


def unchanged_targets(name, before, after):
    changed = {p for p in before.keys() | after.keys() if before.get(p) != after.get(p)}
    return sorted({path for path, corpus in witnesses(name, after)
                   if path not in changed and corpus not in changed})


class Cache:
    def __init__(self, current, *, freeze=False):
        saved = json.loads(INDEX.read_text())
        prior = json.loads(Path('evidence.json').read_text())
        self.pins = {k: current[k] for k in ('compiler', 'rust', 'rustc', 'host')}
        if set(saved['groups']) != {'names', *prior['group_evidence']}:
            raise ValueError('fixed fault inventory changed')
        self.hits = {}
        self.groups = {}
        self.blocked = {}
        self.fast = set()
        self.pending = {}
        self.controls = None
        self.control_count = 0
        self.probe = quick_inputs()
        scheduled = Counter()
        for name, entry in saved['groups'].items():
            rows = results(name, prior)
            if fingerprint(rows) != entry['outcomes'] or sum(map(len, rows.values())) != entry['faults']:
                raise ValueError(f'{name}: corrupt fixed results')
            fresh = inputs(name)
            self.groups[name] = fresh
            counts = limit(name, fresh)
            if freeze:
                scheduled.update(counts)
                continue
            if ('fast' in entry) != (name in prior.get('fixed_fast', [])):
                raise ValueError(f'{name}: fixed probe provenance changed')
            if (fresh == entry['inputs'] and entry.get('fast', self.probe) == self.probe and
                    all(saved[k] == prior[k] == v for k, v in self.pins.items())):
                if 'pending' in entry:
                    self.pending[name] = entry['pending']
                self.hits[name] = rows
                if 'fast' in entry:
                    self.fast.add(name)
                continue
            self.fast.add(name)
            unchanged = unchanged_targets(name, entry['inputs'], fresh)
            if not unchanged:
                scheduled.update(counts)
                continue
            # Split independent witnesses only when the pins are unchanged.
            same_pins = all(saved[k] == prior[k] == v for k, v in self.pins.items())
            changed = {k for k in entry['inputs'].keys() | fresh.keys()
                       if entry['inputs'].get(k) != fresh.get(k)}
            if (same_pins and name == 'place' and 'place/oracle/vectors.txt' in changed
                    and changed <= {'place/oracle/'+f for f in (
                        'vectors.txt', 'mutations.tsv', 'check.py', 'phase_replay.lsrk', 'phases.rs',
                        'stock/check_stock.py', 'stock/calls.py', 'stock/survivors.py')}):
                # Both the new group publication and the previous local
                # run must report the same nine unchanged controls.
                published = json.loads(Path('place/evidence.json').read_text())
                previous = prior['group_evidence']['place']
                for key in ('rust', 'compiler', 'rung1'):
                    assert published[key] == previous[key]
                assert published['fixtures']['sha256'] == previous['fixtures']['sha256']
                assert published['fixtures']['audit_controls'] == rows['boundary']
                assert published['retirement']['rejected'] == rows['retirement']
                self.controls = rows
                self.control_count = len(rows['boundary']) + len(rows['retirement'])
                tests = [path for path, corpus in witnesses(name, fresh) if corpus == 'place/oracle/vectors.txt']
                assert len(tests) + self.control_count == sum(counts.values())
                scheduled.update(tests)
            elif (same_pins and name == 'sizing' and 'sizing/oracle/private.lsrk' in changed
                  and any(p in changed for p in counts)):
                # Unchanged targets with unchanged vectors must wait for
                # the coordinated freeze. Give them no current refusals.
                lines = Path('sizing/oracle/mutations.tsv').read_bytes().splitlines(True)
                jobs = list(witnesses(name, fresh))
                assert len(jobs) == len(lines)
                pending = {}
                for line, (path, corpus) in zip(lines, jobs):
                    if path in changed or corpus in changed:
                        scheduled[path] += 1
                    else:
                        pending[sha(line)] = dict(target=path, corpus=corpus, case=line.decode().split('\t')[0])
                assert 0 < len(pending) < len(lines)
                self.pending[name] = pending
            else:
                self.blocked[name] = unchanged
        excess = {path: n for path, n in scheduled.items() if n > 40}
        if excess:
            raise ValueError(f'fixed faults exceed the per-file limit across providers: {excess}')
        self.prior = prior

    def require_runnable(self):
        # An invalid proof is not authorization to run unrelated mutations.
        # A provider emits one indivisible fixed result. Do not fabricate a
        # partial pass by copying stale outcomes for the untouched files.
        if self.blocked:
            raise ValueError('Stale fixed results would sweep unchanged files. '
                             'No fixed pass started. A matching capture or the coordinated '
                             'freeze is required for: ' + json.dumps(self.blocked, sort_keys=True))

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
        self.require_runnable()
        if self.fast:
            if self.probe != quick_inputs():
                raise ValueError('fixed probe changed during the check')
            current['fixed_fast'] = sorted(self.fast)
        if self.pending:
            current['fixed_pending'] = self.pending
            print('Fixed probes awaiting the coordinated freeze',
                  {k: len(v) for k,v in self.pending.items()}, flush=True)
        if self.control_count:
            current['fixed_controls_reused'] = {'place':self.control_count}
        actual = manifest(current)
        if {n: v['inputs'] for n, v in actual['groups'].items()} != self.groups:
            raise ValueError('fixed inputs changed during the check')
        current['fixed_reused'] = {name: actual['groups'][name]['faults'] for name in self.hits}
        if self.groups.keys() != self.hits.keys():
            INDEX.write_text(json.dumps(actual, indent=2) + '\n')
        verify(current)
        print('Verified previously rejected fixed faults', sum(current['fixed_reused'].values()))
