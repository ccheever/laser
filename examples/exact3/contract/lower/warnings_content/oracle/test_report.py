"""A failed assertion must run to completion on the requested test entry."""
import json

def replay(run,laser,path,**kwargs):
    log=run([laser,'test',path,'--pilot-fuel','200000000','--native-timeout-ms','3600000','--json'],**kwargs)
    report=json.loads(log)
    assert report['test_report_version']==2 and not report['entry_errors']
    entry,=report['entries']
    assert entry['status']=='complete' and entry['tests']
    tests={t['name']:t['status'] for t in entry['tests']}
    assert len(tests)==len(entry['tests']) and set(tests.values())<={'passed','failed'}
    failed={name for name,state in tests.items() if state=='failed'}
    assert bool(failed)==kwargs.get('failure',False) and len(failed)==report['failed']
    assert len(tests)==len(failed)+report['passed']
    print(f"{path} passed {report['passed']}/{len(tests)}",flush=True)
    return len(tests),failed
