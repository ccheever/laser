"""Only a completed test run can prove a match or reject a named mutation."""
import json
import re


def completed(path, source, output):
    report = json.loads(output)
    assert report['test_report_version'] == 2 and not report['entry_errors'], report
    entry, = report['entries']
    assert entry['path'] == str(path) and entry['status'] == 'complete', entry
    assert set(report['arms']) == {'native-o3', 'native-asan-ubsan', 'pilot'}
    tests = entry['tests']
    names = re.findall(r'^(?:pub )?fn (test_\w+)\(', source, re.M)
    assert names and sorted(names) == sorted(t['name'] for t in tests)
    assert all(t['status'] in ('passed', 'failed') for t in tests)
    failed = [t['name'] for t in tests if t['status'] == 'failed']
    assert report['failed'] == len(failed) and report['passed'] == len(names) - len(failed)
    assert report['ok'] == (not failed)
    return report['passed'], failed
