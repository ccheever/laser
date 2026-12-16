"""Accept only a complete libtest run with the same per-name outcomes."""
from collections import Counter
import hashlib
import re

def record(text, exit_code):
    rows=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',text)
    status=re.findall(r'^test (.+?) \.\.\. (ok|FAILED|ignored).*$',text,re.M)
    names=sorted(name for name,_ in status)
    counts=Counter(s for _,s in status)
    data=dict(exit=exit_code)
    for i,k in enumerate(['passed','failed','ignored']):
        data[k]=sum(int(row[i]) for row in rows)
    data['failures']=sorted(name for name,s in status if s=='FAILED')
    data['ignored_names']=sorted(name for name,s in status if s=='ignored')
    data['case_count']=len(names)
    data['cases_sha256']=hashlib.sha256('\n'.join(names).encode()).hexdigest()
    data['complete']=bool(rows and data['passed'] and
        (counts['ok'],counts['FAILED'],counts['ignored'])==
        (data['passed'],data['failed'],data['ignored']) and
        exit_code==(101 if data['failed'] else 0))
    return data

def matches(candidate, reference):
    return bool(candidate['complete'] and reference['complete'] and all(
        candidate[k]==reference[k] for k in ('exit','case_count','cases_sha256',
            'passed','failed','ignored','failures','ignored_names')))

def controls(data):
    # A missing test, an incomplete process and a different failure set
    # must each be caught even when the totals happen to match.
    changed=[dict(data,complete=False),dict(data,cases_sha256=''),
             dict(data,failures=['__other_case__']),dict(data,exit=2)]
    assert matches(data,data) and not any(matches(other,data) for other in changed)
    return len(changed)
