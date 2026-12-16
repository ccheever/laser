"""Require a completed three-arm replay before counting a rejected fault."""
import json
import re

ARMS=['native-o3','native-asan-ubsan','pilot']

def outcome(status,stdout,source,path):
    try:
        data=json.loads(stdout)
    except ValueError:
        return {'result':'build_error'}
    names=re.findall(r'(?m)^pub fn (test_\w+)\(',source)
    if not names or not isinstance(data,dict) or data.get('arms')!=ARMS:
        return {'result':'build_error'}
    if data.get('test_report_version')!=2 or data.get('entry_errors')!=0:
        return {'result':'build_error'}
    entries=data.get('entries')
    if not isinstance(entries,list) or len(entries)!=1:
        return {'result':'build_error'}
    entry=entries[0]
    if entry.get('status')!='complete' or entry.get('error') or entry.get('path')!=str(path):
        return {'result':'build_error'}
    tests=entry.get('tests',[])
    if (sorted(t['name'] for t in tests)!=sorted(names)
        or any(t.get('status') not in ('passed','failed') for t in tests)):
        return {'result':'build_error'}
    failed=data.get('failures')
    if not isinstance(failed,list) or data.get('failed')!=len(failed) or data.get('passed')!=len(names)-len(failed):
        return {'result':'build_error'}
    if any(not isinstance(f,dict) or f.get('test') not in names for f in failed):
        return {'result':'build_error'}
    if (sorted(f['test'] for f in failed)!=sorted(t['name'] for t in tests if t['status']=='failed')
        or any(f.get('path')!=str(path) for f in failed)):
        return {'result':'build_error'}
    if status==0 and data.get('ok') is True and not failed:
        return {'result':'SURVIVED','passed':len(names)}
    if status==1 and data.get('ok') is False and failed:
        return {'result':'refused','failed_tests':[f['test'] for f in failed]}
    return {'result':'build_error'}


def attach(rows,events):
    # kmutate reports any nonzero exit as refused. Require independent
    # evidence from the actual copy and exact mutation before accepting it.
    if not events or events[0].get('changes')!=[] or events[0]['result']!='SURVIVED':
        raise ValueError('unchanged control did not pass')
    pending=events[1:]
    for row in rows:
        before=row['source']
        # kmutate prints a deletion as "(removed)" and consumes the
        # following space together with the negation.
        pattern=re.escape(row['was'])
        after=row['became']
        if (row['was'],after)==('not','(removed)'):
            pattern=r'\bnot[ \t]+'
            after=''
        changes=[before[:m.start()]+after+before[m.end():]
                 for m in re.finditer(pattern,before)]
        match=next((ev for ev in pending if len(ev['changes'])==1
                    and ev['changes'][0][0]==int(row['line'])
                    and ev['changes'][0][1] in changes),None)
        if match is None:
            row['result']='unverified'
            continue
        pending.remove(match)
        if match['result']=='build_error':
            row['result']='build_error'
        elif row['result']!=match['result']:
            row['result']='unverified'
        elif row['result']=='refused':
            row['failed_tests']=match['failed_tests']
        else:
            row['passed']=match['passed']
    if pending:
        raise ValueError('unmatched mutation replay records')
    return events[0]['passed']
