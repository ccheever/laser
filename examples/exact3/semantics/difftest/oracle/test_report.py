"""One complete Laser entry per named file, including for seeded faults."""
def checked(report, source, *, fault=False):
    assert report['test_report_version']==2 and report['entry_errors']==0, report
    entry,=report['entries']
    assert entry['path']==str(source) and entry['status']=='complete' and entry['error'] is None, entry
    assert report['arms']==['native-o3','native-asan-ubsan','pilot']
    tests=entry['tests']
    assert tests and len({t['name'] for t in tests})==len(tests)
    assert all(t['status'] in ('passed','failed') for t in tests)
    assert sum(t['status']=='passed' for t in tests)==report['passed']
    assert sum(t['status']=='failed' for t in tests)==report['failed']
    assert report['ok']==(not fault) and (report['failed']>0)==fault, report
    return report
