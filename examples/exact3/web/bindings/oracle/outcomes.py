"""Validate file selection, completion and test results independently of counts."""
from collections import Counter
from pathlib import Path
import re

def require_complete(result, path, *, fault=False):
    assert result['test_report_version']==2 and result['entry_errors']==0
    entry,=result['entries']
    assert Path(entry['path']).resolve()==path.resolve()
    assert entry['status']=='complete' and entry['error'] is None
    names=re.findall(r'^(?:pub )?fn (test_\w+)\(',path.read_text(),re.M)
    assert names and Counter(t['name'] for t in entry['tests'])==Counter(names)
    counts=Counter(t['status'] for t in entry['tests'])
    assert set(counts)<=set(('passed','failed'))
    assert result['passed']==counts['passed'] and result['failed']==counts['failed']
    if fault:
        assert not result['ok'] and counts['failed']>0
    else:
        assert result['ok'] and counts['failed']==0
    return dict(version=result['test_report_version'],source=path.name,
                status=entry['status'],selected=len(names),entry_errors=result['entry_errors'])
