"""Require exactly the intended cases and distinguish failures from invalid runs."""
import json
import re

def verify_tests(run, laser, label, filename, source, success=True):
    names = re.findall(r'(?m)^(?:pub )?fn (test_\w+)\(',source)
    assert names and len(names)==len(set(names))
    result = run(label,[laser,'test',filename,'--json','--native-timeout-ms','3600000'],success)
    report = json.loads(result)
    assert report['test_report_version']==2 and report['ok']==success
    assert not report['entry_errors']
    assert set(report['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    entry, = report['entries']
    assert entry['path']==filename and entry['status']=='complete',entry
    status = 'passed' if success else 'failed'
    tests = entry['tests']
    assert len(tests)==len(names)
    assert {t['name']:t['status'] for t in tests}==dict.fromkeys(names,status), tests
    assert report[status]==len(names)
    return names
