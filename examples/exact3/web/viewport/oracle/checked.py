"""Check each entry, including the compiler's per-file test status."""
from pathlib import Path

def checked(result,path):
    assert result['ok'] and result['failed']==0 and result['entry_errors']==0
    assert result['test_report_version']==2
    entry,=result['entries']
    assert Path(entry['path']).resolve()==Path(path).resolve()
    assert entry['status']=='complete' and not entry['error']
    assert entry['tests'] and all(t['status']=='passed' for t in entry['tests'])
    assert len(entry['tests'])==result['passed']
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
    return {k:v for k,v in result.items() if k!='entries'}
