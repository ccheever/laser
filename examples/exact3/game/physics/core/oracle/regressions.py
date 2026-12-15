"""Replay each audit counterexample against an independently edited copy."""
import os,subprocess
from pathlib import Path
from mutant import policies,program

def regressions(run,s):
    path=s/'regression.lsrk'
    passed={}
    def trial(code):
        path.write_text(code)
        cmd=[os.environ['LASER'],'run',path,'--entry','pc_trial']
        result=run(*cmd,negative=True).strip()
        if result.isdigit():return int(result)
        assert 'entry failed:' in result,result[:400]
        return 'trap'
    rejected=[]
    for line in Path('oracle/audit-regressions.tsv').read_text().splitlines():
        name,file,before,after=line.split('\t')
        for ieee in policies(file):
            key=(file,ieee)
            if key not in passed:
                passed[key]=program(file,ieee)
                assert trial(passed[key])==0,key
            code=passed[key]
            start=code.index('record PcSoftCoeffs:')
            assert code[start:].count(before)==1,(name,before,code[start:].count(before))
            failure=trial(code[:start]+code[start:].replace(before,after,1))
            if failure:
                rejected.append(dict(name=name,file=file,ieee=ieee,first_failure=failure))
                break
        else:raise AssertionError(('accepted',name))
    return rejected
