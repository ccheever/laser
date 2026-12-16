"""Validate the named native entry, including failures before test execution."""
import json
from pathlib import Path
import re
import sys


def verified(driver, report):
    data = json.loads(Path(report).read_text())
    assert data['test_report_version'] == 2, driver
    assert data['ok'] is True and not data['failed'] and not data['entry_errors'], driver
    assert data['arms'] == ['native-o3', 'native-asan-ubsan', 'pilot'], driver
    assert not data['failures'] and not data['fuel_exhausted'], driver
    entry, = data['entries']
    assert entry['path'] == driver and entry['status'] == 'complete', entry
    assert entry['error'] is None and not entry['fuel_exhausted'], entry
    tests = entry['tests']
    assert tests and all(t['status'] == 'passed' for t in tests), entry
    assert len({t['name'] for t in tests}) == len(tests) == data['passed'], entry
    source = (Path(report).parent / driver).read_text()
    expected = re.findall(r'^pub fn (test_\w+)\(\) -> bool:', source, re.M)
    names = [t['name'] for t in tests]
    assert sorted(names) == sorted(expected), (driver, names, expected)
    return names


if __name__ == '__main__':
    driver, report = sys.argv[1:]
    names = verified(driver, report)
    print(f'{driver} passed {len(names)} tests on all three native arms')
