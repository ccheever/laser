"""One bounded Laser test entry. Invalidated runs are never mutation kills."""
from pathlib import Path
import json

def command(laser, path, milliseconds=90000):
    return [laser,'test',path,'--native-timeout-ms',str(milliseconds),'--json']

def report(process,path):
    data=json.loads(process.stdout)
    assert data['test_report_version']==2 and not data['entry_errors'],str(data)[:800]
    entry,=data['entries']
    assert Path(entry['path']).resolve()==path.resolve()
    assert entry['status']=='complete' and not entry['error'],str(entry)[:800]
    tests=entry['tests']
    assert tests and all(t['status'] in ('passed','failed') for t in tests)
    assert sum(t['status']=='passed' for t in tests)==data['passed']
    assert sum(t['status']=='failed' for t in tests)==data['failed']==len(data['failures'])
    assert data['ok']==(process.returncode==0)==(data['failed']==0)
    assert process.returncode in (0,1)
    for row in [entry]+data['failures']:
        assert row['path']==entry['path']
    for row in [entry]+data['failures']:
        row['path']=path.name
    return data
