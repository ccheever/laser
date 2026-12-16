"""Compare individual outcomes. A matching broken baseline is still broken."""
from collections import Counter
import json
import re
import subprocess
import sys
from stage import root, work

adapter=root/'oracle/adapter'
sys.path.insert(0,str(adapter))
from suite import command, profile_command

def counts(pairs):
    return dict(Counter(result for name,result in pairs))

def summary(mode, status):
    data=(work/(mode+'.log')).read_text()
    match=re.search(r'^ +Running unittests src/lib.rs .*exact[-_]agent[-_]mcp', data, re.M)
    assert match, data[-1800:]
    def cases(s):
        return re.findall(r'^test (.*?) \.\.\. (ok|FAILED|ignored)',s,re.M)
    suite=cases(data[:match.start()])
    dependent=cases(data[match.start():])
    assert len(suite)>0 and len(dependent)>0
    failures=sorted(name for name,value in suite if value=='FAILED')
    targets=re.findall(r'^    `-p contract --test (.*?)`',data,re.M)
    groups={}
    for target in ['plan_bytes','growth','account_work','compile_cost','it/main']:
        part=data.split('Running tests/'+target+'.rs ')[1].split('\n     Running ')[0]
        tests=cases(part)
        if target=='it/main':
            tests=[p for p in tests if p[0].startswith('properties::')]
            target='it/properties'
        groups[target]=counts(tests)
    output=[]
    for block in data.split('\n---- ')[1:]:
        if 'panicked at ' in block:
            body=block.split('panicked at ',1)[1].split('\n\n',1)[0]
            body=body.replace(str(work),'$WORK').replace(str(work.parent.parent),'$SCRATCH')
            output.append(body[:400])
    if 'has overflowed its stack' in data:
        output.append('fatal runtime error: stack overflow, aborting')
    return dict(name=mode,command=' '.join(command),setup='python3 oracle/adapter/suite.py '+mode,
                exit=status,contract=counts(suite),dependent=counts(dependent),assigned=groups,
                failed=failures,targets=targets,stack_abort='has overflowed its stack' in data,output=output)

def integration(entries, run):
    pair=[]
    for mode in ['stock','adapter']:
        print('Testing',mode,flush=True)
        status=subprocess.call([sys.executable,adapter/'suite.py',mode],cwd=work)
        result=summary(mode,status)
        profile=work/(mode+'-profile.log')
        if profile.exists():
            log=profile.read_text()
            result['profile']={'command':' '.join(profile_command),
                               'exit':int((work/(mode+'-profile.exit')).read_text()),
                               'passed':len(re.findall(r'^test profile_duo \.\.\. ok',log,re.M))}
            if result['profile']['exit']: result['profile']['output']=log[-1200:].replace(str(work),'$WORK')
        entries.append(result)
        pair.append(result)
        print(mode,result['contract'],result['dependent'],result['targets'])
    a,b=pair
    more=sorted((Counter(b['failed'])-Counter(a['failed'])).elements())
    removed=sorted((Counter(a['failed'])-Counter(b['failed'])).elements())
    entries.append(dict(name='comparison',added=more,removed=removed,
                        all_passed=not a['exit'] and not b['exit']))
    n=int(run(3,'compare',[sys.executable,adapter/'compare.py']).splitlines()[-1])
    entries[-1]['matched_vectors']=n
    control=json.loads(run(3,'controls',[sys.executable,adapter/'controls.py']).splitlines()[-1])
    entries[-1].update(control)
    assert not more and not removed, (more,removed)
    assert a['stack_abort']==b['stack_abort'] and a['targets']==b['targets']
    assert a['dependent']==b['dependent'] and b['dependent']=={'ok':19}
    assert a['assigned']==b['assigned']
    assert a['exit']==b['exit']
    assert a['profile']['exit']==b['profile']['exit']
    assert a['profile']['passed']==b['profile']['passed']
