"""Require the requested file and a terminal result for every case."""
from pathlib import Path

def complete(report,path,failed=0):
    assert report['ok']==(failed==0) and report['failed']==failed,report.get('failures')
    assert report['test_report_version']==2 and report['entry_errors']==0
    entries=report['entries']
    assert len(entries)==1
    entry=entries[0]
    assert Path(entry['path']).resolve()==Path(path).resolve()
    assert entry['status']=='complete',entry.get('error')
    cases=entry['tests']
    assert cases and len(cases)==report['passed']+failed
    assert len({case['name'] for case in cases})==len(cases)
    assert all(c['status'] in ('passed','failed') for c in cases)
    assert sum(c['status']=='failed' for c in cases)==failed
