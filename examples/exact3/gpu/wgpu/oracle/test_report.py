"""Require each selected entry to finish on all arms, including fault controls."""
import json


def test_file(run, laser, path, negative=False):
    out = run(laser, 'test', path, '--json', expect=1 if negative else 0)
    report = json.loads(out)
    assert report['test_report_version'] == 2
    assert not report['entry_errors'] and not report['fuel_exhausted']
    entry, = report['entries']
    assert entry['path'] == str(path) and entry['status'] == 'complete'
    assert entry['tests'] and not entry['error']
    failed = [row['name'] for row in entry['tests'] if row['status'] == 'failed']
    passed = sum(row['status'] == 'passed' for row in entry['tests'])
    assert passed + len(failed) == len(entry['tests'])
    assert report['failed'] == len(failed) and report['passed'] == passed
    assert report['ok'] == (not negative) and bool(failed) == negative
    return failed if negative else passed
