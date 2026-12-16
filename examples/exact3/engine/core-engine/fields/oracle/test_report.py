"""A failed assertion in a complete entry is evidence. A missing run is not."""
import json
from pathlib import Path


def read(result, path):
    try:
        data=json.loads(result.stdout)
    except ValueError:
        raise RuntimeError((result.stdout+result.stderr)[-1800:]) from None
    if data.get('test_report_version')!=2 or data['entry_errors'] or len(data['entries'])!=1:
        raise RuntimeError(str(data)[-1800:])
    entry=data['entries'][0]
    if Path(entry['path']).resolve()!=path.resolve() or entry['status']!='complete':
        raise RuntimeError(str(entry)[-1800:])
    assert data['arms']==['native-o3','native-asan-ubsan','pilot'] and not data['fuel_exhausted']
    tests=entry['tests']
    assert tests and all(t['status'] in ('passed','failed') for t in tests)
    failed=[t['name'] for t in tests if t['status']=='failed']
    assert data['failed']==len(failed) and data['passed']+len(failed)==len(tests)
    assert result.returncode==int(bool(failed)) and data['ok']==(not failed)
    if failed and not any(t.startswith('test_ce_') for t in failed):
        raise RuntimeError('failure outside fields: '+str(failed))
    return len(tests),failed
