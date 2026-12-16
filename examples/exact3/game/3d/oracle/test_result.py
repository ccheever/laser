"""Validate every requested Laser test entry, including negative replays."""
import json


def require_complete(raw, paths, *, refuse=False):
    result = json.loads(raw)
    assert result['test_report_version'] == 2 and not result['entry_errors'], result
    entries = result['entries']
    assert paths and [e['path'] for e in entries] == paths, (paths, entries)
    statuses = []
    for entry in entries:
        assert entry['status'] == 'complete' and entry['tests'], entry
        statuses.extend(t['status'] for t in entry['tests'])
    assert all(s in ('passed', 'failed') for s in statuses), statuses
    assert result['passed'] == statuses.count('passed'), result
    assert result['failed'] == statuses.count('failed'), result
    assert result['ok'] == (not refuse) and bool(result['failed']) == refuse, result
    return result
