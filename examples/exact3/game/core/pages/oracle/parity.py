"""Accept only a completed three-arm run. A rejected entry is never a kill."""
import json
import os
from pathlib import Path
import subprocess
import sys

def test(file, expected_failure=None):
    file=Path(file)
    result=subprocess.run([os.environ['LASER'],'test',str(file),'--json','--native-timeout-ms','3600000'],
                          stdout=subprocess.PIPE,text=True)
    file.with_suffix('.test.json').write_text(result.stdout)
    report=json.loads(result.stdout)
    assert report['test_report_version']==2 and report['entry_errors']==0, report
    entry,=report['entries']
    assert entry['path']==str(file) and entry['status']=='complete',entry
    assert report['arms']==['native-o3','native-asan-ubsan','pilot']
    tests=entry['tests']
    assert tests and all(t['status'] in ('passed','failed') for t in tests)
    assert report['passed']+report['failed']==len(tests)
    if expected_failure:
        assert result.returncode==1 and not report['ok'] and report['failed']>0, report
        assert any(t['status']=='failed' and t['name'].startswith('test_gc_pages_'+expected_failure)
                   for t in tests), report
    else:
        assert result.returncode==0 and report['ok'] and report['failed']==0, report
        print(f"3-arm parity test {file}: {report['passed']}/{len(tests)} passed")
    return report

if __name__=='__main__':
    test(sys.argv[1])
