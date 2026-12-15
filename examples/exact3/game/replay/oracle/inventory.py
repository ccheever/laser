"""Reconcile coverage with the pinned Rust tree and actual ABI traces."""
import csv
from pathlib import Path
import re


def inventory(data, rust):
    rows = list(csv.DictReader(Path('coverage.csv').open()))
    paths = {r['rust_path'] for r in rows}
    assert len(paths) == len(rows)
    assert paths == {str(p.relative_to(rust)) for p in (rust/'game/replay').rglob('*.rs')}, paths
    calls = set(data['example_exports'])
    by_test = {}
    for run in data['runtime'].values():
        calls.update(run.get('exports', []))
        for test, names in run['replay_tests'].items():
            key = test.split('::')[-1].split(' - ')[0]
            by_test.setdefault(key, []).append(names)
            calls.update(names)
    modules = {p.name: set(re.findall(r'(?m)^pub fn (gr_\w+)\(', p.read_text()))
               for p in Path('.').glob('*.lsrk')}
    result = {}
    for r in rows:
        path = rust/r['rust_path']
        lines = path.read_bytes().count(b'\n')
        assert lines == int(r['rust_lines']), path
        entry = dict(lines=lines, status=r['status'], rung=int(r['rung']))
        if r['kind']=='test':
            assert r['status'] in ('untouched', 'replayed'), path
            names = re.findall(r'#\[test\]\s*(?:#\[.*?\]\s*)*fn\s+(\w+)', path.read_text())
            reached = [n for n in names if n in by_test and all(by_test[n])]
            entry.update(cases=len(names), observed=len(reached))
            if r['status']=='replayed':
                assert names and len(names)==len(reached), path
        else:
            exports = set().union(*(modules.get(f, set()) for f in r['k_paths'].split()))
            entry.update(direct=sorted(exports & calls), without_direct_trace=sorted(exports - calls))
            if entry['rung']==3:
                assert entry['direct'], path
        result[r['rust_path']] = entry
    return result
