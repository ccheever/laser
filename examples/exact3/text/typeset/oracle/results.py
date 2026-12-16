"""Refuse missing, invalidated, unrun or skipped test entries, even in K-only mode."""
import json
from pathlib import Path
import sys

def checked(paths):
    tests = json.loads(Path('replay.log').read_text())
    assert tests['test_report_version'] == 2 and tests['entry_errors'] == 0
    assert tests['ok'] and not tests['failed'] and not tests['fuel_exhausted']
    assert tests['arms'] == ['native-o3','native-asan-ubsan','pilot']
    assert [e['path'] for e in tests['entries']] == paths
    counts = []
    for entry in tests['entries']:
        assert entry['status'] == 'complete' and entry['tests'] and entry['error'] is None
        assert all(t['status'] == 'passed' for t in entry['tests'])
        counts.append(len(entry['tests']))
    wasm = [int(row.split()[0]) for row in Path('wasm.log').read_text().splitlines()]
    assert counts == wasm and sum(wasm) == tests['passed']
    return tests, sum(wasm)

if __name__ == '__main__':
    checked(sys.argv[1:])
