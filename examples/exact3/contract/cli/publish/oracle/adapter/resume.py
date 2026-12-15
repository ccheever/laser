"""After an abort, run all tests the binary did not report, including the crashing case."""
from pathlib import Path
import re,subprocess

def resume(tree,work,name,text):
    m=re.search(r'Running tests/it/main.rs \((.*?)\)\n(.*?fatal runtime error: stack overflow)',text,re.S)
    if not m: return text,[]
    binary=tree/m[1]
    listed=subprocess.check_output([binary,'--list'],cwd=tree/'contract/cli',text=True)
    names=set(re.findall(r'(?m)^(\S+): test$',listed))
    assert names
    names-=set(re.findall(r'(?m)^test (\S+)(?: - should panic)? \.\.\. (?:ok|FAILED|ignored)',m[2]))
    attempts=[]
    parts=[]
    while names:
        # Single-thread output identifies a test even if it aborts before its result.
        group=sorted(names)[:350]
        args=[binary,'--test-threads=1','--exact',*group]
        p=subprocess.run(args,cwd=tree/'contract/cli',stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,errors="replace")
        (work/f'{name}_resume_{len(attempts)}.log').write_text(p.stdout)
        starts=[n for n in re.findall(r'(?m)^test (\S+)(?: - should panic)? \.\.\.',p.stdout) if n in group]
        attempted=set(starts)
        if not attempted and len(group)==1 and p.returncode<0:
            starts=group
            attempted=set(group)
        if not attempted or not attempted.issubset(names):
            raise RuntimeError('unrecognized test output: '+p.stdout[-500:])
        names-=attempted
        item=dict(command='it --test-threads=1 --exact <remaining names>',exit=p.returncode,attempted=len(attempted))
        if p.returncode<0:
            item.update(aborted=starts[-1],output=p.stdout[-320:])
        attempts.append(item)
        parts.append(p.stdout)
    (work/(name+'_remaining.log')).write_text('\n'.join(parts))
    return text[:m.end()]+'\n'+'\n'.join(parts)+text[m.end():],attempts
