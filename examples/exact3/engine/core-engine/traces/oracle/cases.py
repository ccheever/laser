"""List the test-only modules, including helpers and the ignored probes."""
import csv
import hashlib
from pathlib import Path
import re
import harness as h


def inventory():
    rows = {}
    root = h.rust / h.package / 'src'
    assert '#[cfg(all(test, not(exact_native)))]\nmod fuzz_tests;' in (root / 'lib.rs').read_text()
    with open('coverage.csv') as stream:
        for entry in csv.DictReader(stream):
            path = Path(entry['rust_path'])
            source = (h.rust / path).read_text()
            names = re.findall(r'(?m)^#\[test\]\n(?:#\[ignore[^\n]*\]\n)?fn (\w+)\(', source)
            assert len(names) == source.count('#[test]'), path
            cases = []
            if names:
                module = '::'.join(path.relative_to(h.package / 'src').with_suffix('').parts)
                cases = [module + '::' + name for name in names]
            rows[str(path)] = dict(cases=cases, ignored=source.count('#[ignore'),
                                   sha256=hashlib.sha256(source.encode()).hexdigest())
    assert len(rows) == 12 and sum(v['ignored'] for v in rows.values()) == 4
    return rows


def roster():
    return {name: path for path, row in inventory().items() for name in row['cases']}


def run(label):
    return h.exercise(label, ['--lib', 'fuzz_tests::'], roster())
