"""Require a completed three-arm run for every named entry on Update 7."""
import json

OPTIONS = ('--json', '--native-timeout-ms', '3600000')

def validate(output, path, *, mutation=False):
    report = json.loads(output)
    assert report['test_report_version'] == 2, path
    assert report['entry_errors'] == 0 and report['fuel_exhausted'] == 0, path
    assert report['arms'] == ['native-o3','native-asan-ubsan','pilot'], path
    assert [entry['path'] for entry in report['entries']] == [path], path
    entry = report['entries'][0]
    assert entry['status'] == 'complete' and entry['error'] is None, entry
    tests = entry['tests']
    assert tests and all(t['status'] in ('passed','failed') for t in tests), entry
    failed = [t['name'] for t in tests if t['status']=='failed']
    assert report['failed'] == len(failed) and report['passed'] == len(tests)-len(failed)
    if mutation:
        assert not report['ok'] and any(name.startswith('test_rc_') for name in failed), path
    else:
        assert report['ok'] and not failed, path
        print(f'{path} passed all {len(tests)} tests on three native configurations',flush=True)
    return report['passed']
