"""Only a complete three-arm run can pass or reject a mutation."""
import json, os, re, subprocess

def replay(path,commands=None,expected_failure=None):
    cmd=[os.environ['LASER'],'test',str(path),'--json','--native-timeout-ms','3600000']
    if commands is not None:
        commands.append(' '.join(cmd).replace(cmd[0],'$LASER').replace(str(path.parent),'$BUILD'))
    p=subprocess.run(cmd,text=True,stdout=subprocess.PIPE)
    report=json.loads(p.stdout)
    assert report['test_report_version']==2 and report['entry_errors']==0,report
    entry,=report['entries']
    assert entry['path']==str(path) and entry['status']=='complete',entry
    tests=entry['tests']
    names=re.findall(r'(?m)^(?:pub )?fn (test_\w+)\(',path.read_text())
    assert names and sorted(names)==sorted(t['name'] for t in tests)
    assert set(report['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    assert all(t['status'] in ('passed','failed') for t in tests),tests
    failed=[t['name'] for t in tests if t['status']=='failed']
    assert report['failed']==len(failed) and report['passed']==len(tests)-len(failed)
    assert report['ok']==(not failed) and p.returncode==int(bool(failed)),report
    print(path.name,report['passed'],'/',len(tests),'passed',failed)
    if expected_failure is not None:
        assert failed and (not expected_failure or expected_failure in failed),failed
    else:
        assert not failed,report['failures']
    return report['passed']
