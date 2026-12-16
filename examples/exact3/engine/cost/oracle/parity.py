"""Accept stock failures only if Cargo completed both runs with the same named outcomes."""
from collections import Counter
import re

def completed(log,run):
    rows=Counter(re.findall(r'^test (\S+) \.\.\. (ok|FAILED|ignored)(?:, .*)?$',log,re.M))
    counts=run['counts']
    if not rows or not counts:
        return None
    for status,key in [('ok','passed'),('FAILED','failed'),('ignored','ignored')]:
        if sum(n for (_,s),n in rows.items() if s==status)!=counts[key]:
            return None
    # A compile, link, abort or missing test binary is not a stock test failure.
    if run['exit']!=(101 if counts['failed'] else 0):
        return None
    if re.search(r'^(?:error\[|error: (?!test failed, to rerun|[0-9]+ targets? failed))',log,re.M):
        return None
    return rows

def parity(runs, read):
    result={}
    for suffix,key in [('', 'ordinary'), ('-ignored','ignored')]:
        names=['reference'+suffix,'adapter'+suffix]
        left,right=(completed(read(n+'.log'),runs[n]) for n in names)
        result[key]=bool(left and left==right and runs[names[0]]['counts']==runs[names[1]]['counts'])
    dep=runs['dependent']
    result['dependent']=dep['exit']==0 and dep['counts'].get('passed',0)>0 and not dep['failures']
    return result
