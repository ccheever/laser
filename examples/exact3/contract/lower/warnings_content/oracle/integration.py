from collections import Counter
from pathlib import Path
import os,re
from stage import test_overlay

def counts(log):
    suites={'lower':[], 'origin':[]}
    name='lower'
    for line in log.splitlines():
        if 'Running ' in line and ('exact-engine-origin' in line or 'exact_engine_origin' in line): name='origin'
        if 'Doc-tests contract_lower' in line: name='lower'
        if 'Doc-tests exact_engine_origin' in line: name='origin'
        m=re.match(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',line)
        if m: suites[name].append(tuple(map(int,m.groups())))
    report={}
    for name,group in suites.items():
        assert group and sum(x for x,_ in group)>0, name
        report[name]={'passed':sum(x for x,_ in group),'ignored':sum(y for _,y in group)}
    return report

def cargo(run,tree,work,harvest):
    overlay=test_overlay(tree,work,harvest)
    dest=work/('harvest.log' if harvest else 'adapter.log')
    trace=work/'trace.txt'
    os.environ['WC_TRACE']=str(trace)
    if harvest:
        (work/'live.tsv').write_text('')
    else:
        trace.write_text('')
    args=['cargo','test','--offline','--locked','-p','contract-lower','-p','exact-engine-origin','--no-fail-fast']
    log=run(args,overlay,logfile=dest)
    stats=counts(log)
    if not harvest:
        calls=Counter(trace.read_text().splitlines())
        assert calls['op6'] and calls['cl_warnings_sound_fits'] and calls['cl_warnings_count_plan'],calls
        stats['calls']=dict(sorted(calls.items()))
    print(stats,flush=True)
    return stats

def canonical(work):
    lines=(work/'live.tsv').read_text().splitlines()
    for l in lines:
        op,data,want=l.split('\t')
        assert 1<=int(op)<=22 and len(data)%2==len(want)%2==0
    return '\n'.join(sorted(set(lines)))+'\n'
