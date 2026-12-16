"""Reject missing, partial, invalidated or silently skipped Laser tests."""
import json
from pathlib import Path
import re

def validate(path, raw, group=None):
    report=json.loads(raw)
    assert report['test_report_version']==2 and report['entry_errors']==0,report
    entry,=report['entries']
    assert entry['status']=='complete' and Path(entry['path'])==path,entry
    expected=re.findall(r'^(?:pub )?fn (test_\w+)\(',path.read_text(),re.M)
    tests=entry['tests']
    assert expected and sorted(expected)==sorted(t['name'] for t in tests),entry
    assert all(t['status'] in ('passed','failed') for t in tests),entry
    failed=[t['name'] for t in tests if t['status']=='failed']
    assert report['failed']==len(failed) and report['passed']==len(tests)-len(failed)
    if group is None:
        assert report['ok'] and not failed,report
    else:
        assert not report['ok'] and any(n.startswith('test_sc_'+group+'_') for n in failed),report
    return dict(tests=len(tests),failed=failed)
