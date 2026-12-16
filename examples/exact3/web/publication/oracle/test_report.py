"""Each invocation names exactly one unit, including the negative controls."""
from pathlib import Path


def complete(report, source):
    assert report['test_report_version']==2 and report['entry_errors']==0, report
    entry,=report['entries']
    assert Path(entry['path']).resolve()==source.resolve(), entry
    assert entry['status']=='complete', entry
    tests=entry['tests']
    assert tests and len(tests)==report['passed']+report['failed']
    assert all(test['status'] in ('passed','failed') for test in tests), entry
    assert report['arms']==['native-o3','native-asan-ubsan','pilot']
    assert report['ok']==(report['failed']==0)
