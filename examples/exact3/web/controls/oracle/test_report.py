"""Only completed test entries are evidence. A timeout is not a refusal."""
import json

def arguments(path):
    return ['test',path,'--native-timeout-ms','3600000','--json']

def report(raw,path,negative=False):
    data=json.loads(raw)
    assert data['test_report_version']==2 and data['entry_errors']==0
    assert data['arms']==['native-o3','native-asan-ubsan','pilot']
    entry,=data['entries']
    assert entry['path']==str(path) and entry['status']=='complete',entry.get('error')
    tests=entry['tests']
    assert tests and all(t['status'] in ['passed','failed'] for t in tests)
    assert data['passed']==sum(t['status']=='passed' for t in tests)
    assert data['failed']==sum(t['status']=='failed' for t in tests)
    assert not data['fuel_exhausted']
    assert data['ok']!=negative and bool(data['failed'])==negative
    return data
