"""Reject missing files, incomplete runs and invalidated native executions."""
import json
import os
from pathlib import Path


def test_arguments(args):
    if len(args) >= 2 and str(args[0]) == os.environ['LASER'] and args[1] == 'test':
        # All store clients name exactly one entry per invocation.
        assert len(args) == 4 and args[3] == '--json', args
        return (*args, '--native-timeout-ms', '3600000')
    return args


def complete(args, output, code, *, reject=False):
    if len(args) < 2 or str(args[0]) != os.environ['LASER'] or args[1] != 'test':
        return
    result = json.loads(output)
    assert result['test_report_version'] == 2 and result['entry_errors'] == 0, result
    entry, = result['entries']
    assert Path(entry['path']) == Path(args[2]), result
    assert entry['status'] == 'complete' and entry['error'] is None, result
    tests = entry['tests']
    assert tests and all(t['status'] in ('passed', 'failed') for t in tests), result
    assert len({t['name'] for t in tests}) == len(tests), result
    failed = sum(t['status'] == 'failed' for t in tests)
    assert result['failed'] == failed and result['passed'] == len(tests) - failed, result
    assert code == int(reject) and result['ok'] is (not reject) and bool(failed) == reject, result
