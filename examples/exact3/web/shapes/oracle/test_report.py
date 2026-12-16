"""Accept only completed entries, including for a deliberately failing mutant."""
import hashlib
from pathlib import Path


def checked(result, path):
    assert result['test_report_version']==2 and not result['entry_errors']
    entry,=result['entries']
    assert Path(entry['path']).resolve()==path.resolve()
    assert entry['status']=='complete' and not entry['error']
    tests=entry['tests']
    assert tests and all(t['status'] in ('passed','failed') for t in tests)
    assert result['passed']==sum(t['status']=='passed' for t in tests)
    assert result['failed']==len(tests)-result['passed']
    assert not result.get('fuel_exhausted') and result['ok']==(result['failed']==0)
    return dict(ok=result['ok'],passed=result['passed'],failed=result['failed'],
                test_report_version=2,entry_errors=result['entry_errors'],
                path=path.name,status=entry['status'],
                names_sha256=hashlib.sha256('\n'.join(t['name'] for t in tests).encode()).hexdigest())


if __name__=='__main__':
    import sys,json
    print(checked(json.load(sys.stdin),Path(sys.argv[1])))
