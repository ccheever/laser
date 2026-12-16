"""Validate Laser v2 execution before counting either passes or rejected faults."""
import json
from pathlib import Path

def checked(output, paths, negative=False):
    report = json.loads(output)
    assert report['test_report_version'] == 2 and not report['entry_errors'], report
    entries = report['entries']
    assert [Path(e['path']) for e in entries] == list(map(Path, paths)), entries
    totals = {'passed': 0, 'failed': 0}
    for entry in entries:
        assert entry['status']=='complete' and not entry['error'] and entry['tests'], entry
        for test in entry['tests']:
            totals[test['status']] += 1
        entry['path'] = Path(entry['path']).name
    assert all(report[key]==count for key,count in totals.items())
    assert report['ok']==(not negative) and bool(totals['failed'])==negative
    for fault in report['failures']:
        fault['path'] = Path(fault['path']).name
    return report
