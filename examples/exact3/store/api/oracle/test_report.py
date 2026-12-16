"""Reject a skipped, invalidated, missing or extra Laser test entry."""
import json
from pathlib import Path
import sys


def complete(report, source):
    assert report['test_report_version'] == 2 and not report['entry_errors'], report
    entry, = report['entries']
    assert entry['path'] == source and entry['status'] == 'complete', entry
    assert entry['tests'] and len(entry['tests']) == report['passed'] + report['failed']
    assert all(t['status'] in ('passed', 'failed') for t in entry['tests']), entry
    assert len(report['arms']) == 3


if __name__ == '__main__':
    data = json.loads(Path(sys.argv[1]).read_text())
    complete(data, sys.argv[2])
    assert data['ok'] and not data['failed']
