"""Run every unreported integration case after a libtest process abort."""
from pathlib import Path
import os
import re
import subprocess


def recover(text,tree,env,log):
    match=re.search(r'Running tests/it/main.rs \(([^)]+)\)(.*?)(?=\n +Running |\Z)',text,re.S)
    if not match or 'process didn' not in match[2]:
        return ''
    exe=tree/match[1]
    cwd=tree/'contract/cli'
    listing=subprocess.check_output([exe,'--list'],cwd=cwd,env=env,text=True)
    names=re.findall(r'^(\S+): test$',listing,re.M)
    seen=set(re.findall(r'^test (\S+)(?: - should panic)? \.\.\. (?:ok|FAILED|ignored)',match[2],re.M))
    remaining=[name for name in names if name not in seen]
    assert len(names)>0 and len(set(names))==len(names)
    output=[]
    def run(group):
        if not group:
            return
        p=subprocess.run([exe,'--test-threads=2','--exact',*group],cwd=cwd,env=env,
                         stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        output.append(p.stdout)
        reported=set(re.findall(r'^test (\S+)(?: - should panic)? \.\.\. (?:ok|FAILED|ignored)',p.stdout,re.M))
        missing=[name for name in group if name not in reported]
        if missing:
            if len(group)==1:
                output.append('ABORT '+group[0]+' exit '+str(p.returncode)+'\n')
                return
            half=len(missing)//2
            run(missing[:half])
            run(missing[half:])
    for name in remaining:
        if name.startswith('stack_depth::'):
            run([name])
    run([name for name in remaining if not name.startswith('stack_depth::')])
    data='\n'.join(output)
    log.write_text(data)
    return data
