"""Reject missing, invalidated and incomplete compiler test entries."""
import json


def native(run, laser, cwd, path, log, count, failure=None):
    data = json.loads(run(2, laser, 'test', path, '--target=native64', '--json',
                          '--native-timeout-ms', '3600000', cwd=cwd, log=log,
                          refuse=failure is not None))
    assert data['test_report_version'] == 2 and data['entry_errors'] == 0
    entry, = data['entries']
    assert entry['path'] == path and entry['status'] == 'complete' and entry['error'] is None
    assert data['ok'] == (failure is None)
    tests = entry['tests'] + entry['imported_tests']
    assert len(tests) == count and data['passed'] == count - int(failure is not None)
    failed = [test['name'] for test in tests if test['status'] != 'passed']
    assert failed == ([] if failure is None else [failure])
    assert data['failed'] == len(failed) and data['fuel_exhausted'] == 0
    assert all(test['status'] in ('passed', 'failed') for test in tests)
    print(path, data['passed'], 'passed,', data['failed'], 'failed', flush=True)
