"""Use the lead's scratch copy and compiler wrapper. Keep original tests."""
import os
from pathlib import Path
import re
import sys
from group_runner import run, work, rust, repo, evidence, failures, clean
from adapter.install import install

helper=repo.parent/'oracle/adapter'
tree=work/'tree'
args=['cargo','test','--offline','--locked','--no-fail-fast','-p','contract','-p','exact-agent-mcp','--','--test-threads=2']

def summary(output):
    part=re.split(r'^ +Running unittests src/lib.rs \(.*exact[-_]agent[-_]mcp',output,maxsplit=1,flags=re.M)
    assert len(part)==2, output[-1000:]
    results={}
    for name,text in zip(['contract','exact-agent-mcp'],part):
        groups=re.findall(r'^test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored;',text,re.M)
        assert groups
        totals=[sum(map(int,col)) for col in zip(*groups)]
        failed=sorted(re.findall(r'^test (\S+) \.\.\. FAILED$',text,re.M))
        assert len(failed)==totals[1],(totals,failed)
        results[name]=dict(passed=totals[0],failed=failed,ignored=totals[2])
    results['native_cases']=re.findall(r'^test ((?:windows_shortcuts|window_commands|dataset)::\S+) \.\.\. ok$',part[0],re.M)
    return results

def suite(stage,log):
    if stage=='stock':
        run(3,'copy',['python3',helper/'integrate.py','stock','native'])
        return {}
    (work/'bindings.rs').write_text('#[path="abi/words.rs"] pub mod words_abi;\n')
    run(3,'bindings',['rustc','--edition=2024','--crate-name','cli_k','--crate-type','rlib','-O',
        'bindings.rs','-Lnative=.','-lstatic=words','-o','libcli_k.rlib'])
    install(work,rust)
    return dict(CLI_WORK=str(work),RUSTC_WRAPPER=str(helper/'compiler.py'),
                RUSTDOCFLAGS='-L dependency='+str(work)+' --extern cli_k='+str(work/'libcli_k.rlib'))

def compare():
    old,new=evidence['rungs']['3'][-1]['stock'],evidence['rungs']['3'][-1]['adapted']
    for name in ('contract','exact-agent-mcp'):
        added=set(new[name]['failed'])-set(old[name]['failed'])
        if added or not new[name]['passed']: failures.append('new failures '+str(sorted(added)))
    if old['native_cases']!=new['native_cases'] or not new['native_cases']: failures.append('native integration')

def suites():
    results={}
    fixtures=work/'fixtures'
    fixtures.mkdir(exist_ok=True)
    for stage in ('stock','adapted'):
        env=suite(stage,stage)
        output=run(3,stage,args,cwd=tree,exits=(0,101),TMPDIR=str(fixtures),**env)
        results[stage]=summary(output)
        if results[stage]['contract']['failed']:
            evidence['rungs']['3'][-1]['output']=clean(output[-1200:])
    evidence['rungs']['3'].append(results)
    compare()
