"""Audit the shared declarations and the crate partition before running the oracle."""
import collections
import csv
import hashlib
import json
import re


def audit(src, tree):
    digest = hashlib.sha256((src / 'types.lsrk').read_bytes()).hexdigest()
    assert digest in (src / 'PLAN.md').read_text(), 'shared interface drift'
    with (src / 'GROUPS.tsv').open() as f:
        groups = list(csv.DictReader(f, delimiter='\t'))
    owners, states = {}, {}
    for g in groups:
        name, state = g['group'], g['state']
        assert re.fullmatch('[a-z0-9_]+', name) and name not in states
        assert state in ('lead', 'open', 'done')
        needs = [] if g['needs'] == '-' else g['needs'].split(',')
        assert all(n in states for n in needs), name
        ready = all(states[n] == 'done' for n in needs)
        assert g['ready'] in ('yes', 'no')
        if state == 'open' and ready:
            assert g['ready'] == 'yes', name
        states[name] = state
        for path in g['paths'].split(','):
            assert path not in owners, path
            owners[path] = name
    paths = {str(f.relative_to(tree)) for f in (tree / 'contract/lower').rglob('*.rs')}
    assert paths == owners.keys(), paths.symmetric_difference(owners)
    rows = project(src, tree)
    assert sorted(owners) == sorted(r['rust_path'] for r in rows)
    files, lines = collections.Counter(), collections.Counter()
    for r in rows:
        path, status, rung = r['rust_path'], r['status'], int(r['rung'])
        size = len((tree / path).read_bytes().split(b'\n'))
        assert int(r['rust_lines']) == size, path
        assert status in ('complete', 'partial', 'adapter', 'untouched', 'replayed')
        assert 0 <= rung <= 4 and (status != 'untouched' or rung == 0)
        if states[owners[path]] == 'done':
            assert status in ('complete', 'replayed') and rung >= 2, path
        if status == 'replayed' and r['kind'] != 'test':
            # The assignment classifies work.rs by path. The parent
            # compiles this module only in the Rust test configuration.
            assert path == 'contract/lower/src/origin/work.rs', path
            parent = (tree / 'contract/lower/src/origin.rs').read_text()
            assert '#[cfg(test)]\nmod work;' in parent
            assert '#[test]' in (tree / path).read_text()
        for part in r['k_paths'].split():
            assert (src / part).is_file(), part
        files[rung] += 1
        lines[rung] += size
    assert len(rows) == 186 and sum(lines.values()) == 76949
    return dict(types_sha256=digest, groups=len(states), files_by_rung=files,
                lines_by_rung=lines)


def k_files(src, folder, parts):
    for part in re.split(r'[;,\s]+', parts.strip()):
        if not part:
            continue
        file = folder / part
        if file.is_dir() and file.is_relative_to(folder / 'vendor'):
            members = []
            for name in ('sources.txt', 'vendor.txt'):
                manifest = folder / name
                if manifest.is_file():
                    for line in manifest.read_text().splitlines():
                        rel = line.partition('#')[0].strip()
                        if rel.startswith(part + '/') and rel.endswith('.lsrk'):
                            members.append(folder / rel)
            assert members and file.resolve().is_relative_to(src), file
            for member in members:
                assert member.is_file() and member.resolve().is_relative_to(file.resolve()), member
                yield str(member.relative_to(src))
            continue
        if not file.is_file():
            file = src / part
        file = file.resolve()
        assert file.is_relative_to(src) and file.is_file(), file
        yield str(file.relative_to(src))


def project(src, tree):
    """Use one writer per file. Unpublished groups contribute no credit."""
    with (src / 'GROUPS.tsv').open() as f:
        groups = list(csv.DictReader(f, delimiter='\t'))
    rows = {}
    for group in groups:
        folder = src if group['group'] == 'foundation' else src / group['group']
        ledger = folder / 'coverage.csv'
        paths = set(group['paths'].split(','))
        claimed = {}
        if ledger.is_file():
            with ledger.open(newline='') as f:
                for row in csv.DictReader(f):
                    path = row['rust_path']
                    assert path in paths and path not in claimed, (ledger, path)
                    claimed[path] = row
            assert paths == claimed.keys(), (ledger, paths - claimed.keys())
            if any(int(r['rung']) for r in claimed.values()):
                assert json.loads((folder / 'evidence.json').read_text()), ledger
        else:
            assert group['state'] == 'open', ledger
        for path in sorted(paths):
            assert path not in rows, path
            data = (tree / path).read_bytes()
            size = len(data.split(b'\n'))
            test = '/tests/' in path or path.endswith(('_tests.rs', '/tests.rs'))
            kind = 'test' if test else 'build' if path.endswith('/build.rs') else 'src'
            row = claimed.get(path)
            if row is None:
                row = dict(rust_path=path, rust_lines=str(size), kind=kind,
                           status='untouched', rung='0', k_paths='', notes='No group ledger yet')
            assert row['kind'] == kind, (ledger, path)
            assert int(row['rust_lines']) in (size, data.count(b'\n')), (ledger, path)
            row['rust_lines'] = str(size)
            row['k_paths'] = ' '.join(k_files(src, folder, row['k_paths']))
            rows[path] = row
    return [rows[path] for path in sorted(rows)]
