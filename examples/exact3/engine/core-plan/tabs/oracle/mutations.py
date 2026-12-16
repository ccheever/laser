"""Compile independent faulty copies in a single invocation, each with its own tests."""
import json, re, subprocess
from pathlib import Path

seeds = [
    ('open','route.key==group.key','route.key!=group.key'),
    ('open','if held: picked=0','if held: picked=first'),
    ('open','if row.back!=0:', 'if row.back==0:'),
    ('open','tab.direct==0 or', 'tab.direct==1 or'),
    ('open','picked==0 and cp_tabs_named', 'picked!=0 and cp_tabs_named'),
    ('open','if group.visited: continue','if not group.visited: continue'),
    ('scan','if id>=(p[4]-p[3])/2:', 'if id>(p[4]-p[3])/2:'),
    ('scan','prop==p[8]', 'prop!=p[8]'),
    ('scan','p[expr+1]', 'p[expr]'),
    ('windows','if root: return 7','if root: return 2'),
    ('windows','if replacement: return 6','if replacement: return 5'),
    ('windows','candidates[i]==path','candidates[i]!=path'),
    ('windows','pairs[2*count+1]=j','pairs[2*count+1]=i'),
    ('facts','hole==0 and','hole!=0 and'),
    ('facts','row.direct=0','row.direct=1'),
    ('facts','skip: hole!=0','skip: hole==0'),
    ('state','if made or requested:', 'if made and requested:'),
    ('state','asked<=seen','asked<seen'),
    ('state','not (linked and hook)','not (linked or hook)'),
    ('state','if not cp_tabs_contains(ids: order','if cp_tabs_contains(ids: order'),
    ('mounted','+2]>first','+2]>=first'),
    ('mounted','if up==0 or cp_tabs_contains','if up==0 or not cp_tabs_contains'),
]

def variant(index, family, before, after, tests):
    code=Path(family+'.lsrk').read_text()
    assert code.count(before)==1,before
    code=code.replace(before,after)
    if family=='state':
        trials=tests('state')
    elif family=='facts' and before!='row.direct=0':
        trials=Path('oracle/facts.lsrk').read_text().split('@export_abi')[1]
    else:
        trials=tests(family).removeprefix(tests('state'))
    # Rename local definitions and calls in this copy, leaving shared
    # dependencies linked to the unmutated providers.
    text=(code+'\n'+trials).replace('@export_abi\n','')
    names=set(re.findall(r'^(?:pub )?(?:fn|record) (\w+)',text,re.M))
    def rename(match):
        name=match[0]
        if name not in names: return name
        if name.startswith('test_'):return 'test_cp_tabs_fault_'+str(index)+'_'+name[5:]
        return name+'_fault_'+str(index)
    return re.sub(r'\b\w+\b',rename,text)

def verify(work,laser,source,tests,log):
    faults=[variant(i,*seed,tests) for i,seed in enumerate(seeds)]
    (work/'fault.lsrk').write_text(source+'\n'+'\n'.join(faults))
    args=[laser,'test','fault.lsrk','--json','--pilot-fuel','200000000']
    result=subprocess.run(args,cwd=work,capture_output=True,text=True)
    (work/'fault.json').write_text(result.stdout)
    if not result.stdout: print(result.stderr[-2000:])
    summary=json.loads(result.stdout)
    entry=summary['entries'][0]
    assert result.returncode==1 and entry['status']=='complete' and summary['failed']>0, str(summary)[:1500]
    lost=set()
    for test in entry['tests']:
        if test['status']=='failed':
            lost.add(int(re.search('fault_(\\d+)_',test['name'])[1]))
    survived=[s for i,s in enumerate(seeds) if i not in lost]
    row=dict(command='$LASER test fault.lsrk --json --pilot-fuel 200000000',mutations=seeds,
             exit=result.returncode,refused=len(lost),survived=survived)
    log.append(row)
    print('Refused',len(lost),'survivors',survived,flush=True)
    assert not survived
