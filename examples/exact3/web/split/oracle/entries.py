"""A rejected or invalidated file must never count as a test witness."""
from pathlib import Path

def complete(report,path):
    assert report['test_report_version']==2 and report['entry_errors']==0, report.get('error')
    entry,=report['entries']
    assert Path(entry['path']).resolve()==path.resolve() and entry['status']=='complete',entry.get('error')
    tests=entry['tests']
    assert tests and len(tests)==report['passed']+report['failed']
    assert all(t['status'] in ('passed','failed') for t in tests)
    assert sum(t['status']=='failed' for t in tests)==report['failed']
    return len(tests)
