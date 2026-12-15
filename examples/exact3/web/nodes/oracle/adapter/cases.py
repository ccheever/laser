"""Isolate selected original cases to observe first-use table and activation calls."""
import json
import os
import re
import subprocess
import sys
from pathlib import Path

def observe(executable,work):
    pattern=r'^test (regressions_tests::\w+|projection::nodes_tests::(?:property_acceptance::)?\w+) \.\.\. ok$'
    cases=re.findall(pattern,(work/'group.log').read_text(),re.M)
    assert len(cases)==14+24+21,len(cases)
    return replay(executable,work,cases,'observed')

def standalone(work):
    text=(work/'nodes.log').read_text()
    rows={}
    for path,label,count in [('tests/nodes.rs','nodes',2),('tests/support/wprops-test.rs','wprops',21)]:
        direct=text.split('Running '+path+' (',1)[1]
        exe=direct.split(')\n',1)[0]
        cases=re.findall(r'^test (\w+) \.\.\. ok$',direct.split('test result:',1)[0],re.M)
        assert len(cases)==count,(path,len(cases))
        rows[label]=replay((work/'integration'/exe).resolve(),work,cases,label)
    return rows

def replay(executable,work,cases,label):
    out=work/'cases'
    out.mkdir(exist_ok=True)
    rows={}
    for case in sorted(cases):
        trace=out/(case+'.trace')
        trace.write_bytes(b'')
        cmd=[executable,'--exact',case,'--include-ignored']
        result=subprocess.run(cmd,cwd=work/'integration/web',capture_output=True,text=True,
            env=dict(os.environ,NODES_DETAIL="1",NODES_TRACE=str(trace),EXACT_NODES_CASES=str(out/'browser.json')))
        calls=trace.read_text().splitlines()
        ok=result.returncode==0 and '1 passed' in result.stdout
        rows[case]=dict(ok=ok,traces=len(calls),operations=sorted(set(calls)))
        if not ok:
            rows[case]['error']=(result.stdout+result.stderr)[-1000:].replace(str(work),'$TMPDIR')
        print(case,ok,len(calls),flush=True)
        (work/(label+'-observed.json')).write_text(json.dumps(rows,indent=2)+'\n')
    assert all(row['ok'] for row in rows.values())
    return rows

if __name__=='__main__':
    observe(Path(sys.argv[1]),Path(os.environ['TMPDIR']))
