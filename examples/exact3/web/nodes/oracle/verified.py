"""Require all entries and all three arms of an actual Laser test run."""
from pathlib import Path
import os

def verified(result,path):
    assert result['ok'] and result['failed']==0 and result['passed']>0
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
    assert result['test_report_version']==2 and not result['entry_errors']
    entry,=result['entries']
    assert Path(entry['path']).resolve()==path.resolve()
    assert entry['status']=='complete' and len(entry['tests'])==result['passed']
    assert all(test['status']=='passed' for test in entry['tests'])
    entry['path']='$TMPDIR/'+str(path.relative_to(Path(os.environ['TMPDIR'])))
    return result
