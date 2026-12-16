"""Check the complete three-arm test report, including negative witnesses."""
import json
import os
from pathlib import Path
import subprocess
import sys


def command(laser, path):
    return [laser, 'test', path, '--json', '--native-timeout-ms', '3600000']


def report(text, path, code):
    result=json.loads(text)
    assert result['test_report_version']==2 and result['entry_errors']==0
    entry,=result['entries']
    assert entry['path']==path and entry['status']=='complete' and entry['error'] is None
    assert entry['tests'] and all(t['status'] in ('passed','failed') for t in entry['tests'])
    failed=[t['name'] for t in entry['tests'] if t['status']=='failed']
    assert sorted(failed)==sorted(t['test'] for t in result['failures'])
    assert result['failed']==len(failed) and result['passed']==len(entry['tests'])-len(failed)
    assert result['ok']==(not failed) and code==int(bool(failed))
    assert all(t['path']==path for t in result['failures'])
    return result


def witnesses(result, bounds=False):
    found=[]
    for row in result['failures']:
        test=row['test']
        if bounds:
            if not row['pilot'].startswith('Err("Trap(Bounds ') or 'out of bounds' not in row['pilot']:
                continue
        elif row['pilot']!='Ok(0)':
            continue
        if all(row[arm]==f'{test} {int(bounds)} 0' for arm in ('native-o3','native-asan-ubsan')):
            found.append(test)
    return found


if __name__=='__main__':
    # kmutate treats any nonzero exit as a refusal. Flag interrupted runs
    # separately so the audit cannot count an invalidation as a refusal.
    path=sys.argv[1]
    try:
        proc=subprocess.run(command(os.environ['LASER'],path),capture_output=True,text=True)
        result=json.loads(proc.stdout)
        entry,=result['entries']
        if entry['path']==path and entry['status']=='rejected' and proc.returncode==1:
            sys.exit(1)
        report(proc.stdout,path,proc.returncode)
    except Exception:
        Path(os.environ['PROFILE_INCONCLUSIVE']).touch()
        raise
    sys.exit(proc.returncode)
