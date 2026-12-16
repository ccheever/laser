"""Check the versioned report from laser test, including negative tests."""
import json, subprocess

def verify(work,laser,name,log,expected=()):
    cmd=[laser,'test',name,'--json','--pilot-fuel','200000000','--native-timeout-ms','3600000']
    result=subprocess.run(cmd,cwd=work,capture_output=True,text=True)
    (work/(log+'.log')).write_text(result.stdout)
    (work/(log+'.stderr')).write_text(result.stderr)
    report=json.loads(result.stdout)
    assert report['test_report_version']==2 and report['entry_errors']==0
    assert set(report['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    entry,=report['entries']
    assert entry['path']==name,entry['path']
    assert entry['status']=='complete' and not entry['error'],entry.get('error')
    assert not report['fuel_exhausted'] and not entry['fuel_exhausted']
    tests=entry['tests']
    passed=[t['name'] for t in tests if t['status']=='passed']
    failed=[t['name'] for t in tests if t['status']=='failed']
    assert tests and report['passed']==len(passed) and report['failed']==len(failed)
    assert len(passed)+len(failed)==len(tests)
    assert sorted(failed)==sorted(expected),(set(expected)-set(failed),report['failures'][:2])
    assert sorted(f['test'] for f in report['failures'])==sorted(failed)
    for f in report['failures']:
        assert f['pilot']=='Ok(0)' and f['o3_success'] and f['checked_success'],f
        assert all(f[arm]==f['test']+' 0 0' for arm in ('native-o3','native-asan-ubsan')),f
    assert report['ok']==(not expected) and result.returncode==int(bool(expected))
    return passed
