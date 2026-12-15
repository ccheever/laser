"""Repeat failing integration cases on stock, without altering any test."""
from pathlib import Path
import json, re
from suites import checkout,runtime,suite,work
from cargo_results import update

def stock():
    checkout()
    cases=json.loads(Path('oracle/stock-tests.json').read_text())
    names=sorted({v for values in cases.values() for v in values})
    args=' '.join('--test '+k for k in cases)+' -- --exact '+' '.join(names)
    data=suite('stock-failures',args,runtime())
    text=(work/'stock-failures.log').read_text(errors='replace')
    update(data,text)
    data['assertions']=[re.sub(r'/Users/[^ ]*|/home/[^ ]*','[scratch]',f'{test} {at} {msg}')[:300]
        for test,at,msg in re.findall(r"thread '([^']+)' .*? panicked at (.*?):\n([^\n]*)",text)]
    data['passed_tests']=[s for s in re.findall(r'^test (.+) \.\.\. ok$',text,re.M) if s in names]
    assert data['passed']+data['failed']==sum(map(len,cases.values()))
    Path('oracle/stock-results.json').write_text(json.dumps(data,indent=2)+'\n')
    return data['exit']

if __name__=='__main__':raise SystemExit(stock())
