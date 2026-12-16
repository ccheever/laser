"""Replay each audit counterexample against an independently edited copy."""
from pathlib import Path
from mutant import policies,program

def regressions(trials):
    passed={}
    rejected=[]
    for line in Path('oracle/audit-regressions.tsv').read_text().splitlines():
        name,file,before,after=line.split('\t')
        for ieee in policies(file):
            key=(file,ieee)
            if key not in passed:
                passed[key]=program(file,ieee)
            code=passed[key]
            start=code.index('record PcSoftCoeffs:')
            assert code[start:].count(before)==1,(name,before,code[start:].count(before))
            failure=trials.compare(code,code[:start]+code[start:].replace(before,after,1),'pc_trial')
            if failure:
                rejected.append(dict(name=name,file=file,ieee=ieee,first_failure=failure))
                break
        else:raise AssertionError(('accepted',name))
    return rejected
