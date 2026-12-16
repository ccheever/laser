"""Compare actual Rust outcomes without conflating differential and rung-3 success."""
from collections import Counter
from pathlib import Path
import re


def compare_runs(stock, linked):
    before, after = (Counter(run['failures']) for run in (stock, linked))
    linked['new_failures'] = sorted((after-before).elements())
    linked['missing_failures'] = sorted((before-after).elements())
    for row in (stock, linked):
        if not row.get('passed') or len(row['failures']) != row.get('failed'):
            return False
        if row['exit'] != (101 if row['failed'] else 0):
            return False
    # A skipped target, changed ignore count or a failed compile is not a match.
    return (not linked['new_failures'] and linked['ignored']==stock['ignored']
            and linked['passed']-stock['passed']==len(linked['missing_failures'])
            and bool(linked.get('traced_entries',linked.get('calls'))))


def suites(work, label):
    # Keep names local to each binary. Nested child test reports do not
    # affect the totals of their parent.
    log=(work/(label+'.log')).read_text()
    parts=re.split(r'(?m)^ +(?:Running ([^\n]+\.rs) \(|Doc-tests (\S+))',log)[1:]
    results={}
    for path,doc,body in zip(parts[::3],parts[1::3],parts[2::3]):
        key=path or 'doc '+doc
        rows=re.findall(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',body)
        if not rows or key in results:
            raise ValueError((label,key,'missing or repeated result'))
        passed,failed,ignored=map(int,rows[-1])
        names=[]
        if failed:
            block=body.rsplit('test result:',1)[0].rsplit('\nfailures:\n',1)[-1]
            names=re.findall(r'(?m)^    (\S+)$',block)
            assert len(names)==failed,(key,names,failed)
        results[key]=(passed+failed,ignored,Counter(names))
    return results


def differences(work, stock, linked):
    before,after=(suites(work,name) for name in (stock,linked))
    assert before and after
    return [key for key in sorted(before.keys()|after.keys())
            if key not in before or key not in after or before[key][:2]!=after[key][:2]
            or after[key][2]-before[key][2]]


def controls():
    base=dict(exit=101,passed=2,failed=1,ignored=1,failures=['old'],traced_entries=1)
    assert compare_runs(base,base.copy())
    assert compare_runs(base,dict(base,exit=0,passed=3,failed=0,failures=[]))
    bad=[dict(failures=['new']),dict(passed=1,failed=2,failures=['old','new']),
         dict(passed=1),dict(ignored=2),dict(exit=1),dict(traced_entries=0)]
    for change in bad:
        assert not compare_runs(base,dict(base,**change)),change
    return len(bad)


def helpers(work, label, case=None):
    path=work/('capture.trace' if label=='capture' else label+'.helpers')
    rows=Counter()
    for line in path.read_text().splitlines():
        name,row=line.split('\t',1)
        if row.startswith('helper ') and (case is None or name==case):
            rows[name,row]+=1
    return rows


def helper_control(work, cargo, suite):
    expected=helpers(work,'capture')
    actual=helpers(work,'assigned')
    assert expected and actual==expected, (len(actual),len(expected))
    case=next(name for name,row in expected if not row.endswith(' '))
    target=next(path for path in suites(work,'assigned')
                if re.search(r'^test '+re.escape(case)+r' \.\.\. ok$',
                (work/'assigned.log').read_text().split('Running '+path+' (',1)[1].split('     Running ',1)[0],re.M))
    label='skip-web_head_emit'
    result=suite(label,cargo+['--test',Path(target).stem,case],
                 extra=['--exact','--nocapture'],fault='web_head_emit')
    before=helpers(work,'capture',case)
    after=helpers(work,label,case)
    assert before and after and before!=after
    assert sum(before.values())==sum(after.values())
    result.update(mismatched_outputs=sum((before-after).values()),case=case,
                  reference_calls=sum(expected.values()),comparison_passed=False)
    return result
