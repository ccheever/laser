"""Capture the first diagnostic per failed Rust case, keeping log paths portable."""
from pathlib import Path
import re

def excerpts(log,work):
    for name,body in re.findall(r'^---- (.+?) stdout ----\n(.*?)(?=^---- .+? stdout ----|^failures:$|\Z)',log,re.M|re.S):
        body=body.replace(str(work),'$WORK')
        lines=body.splitlines()
        if name!='compile_cost':
            start=next((i for i,l in enumerate(lines) if 'panicked at ' in l),0)
            lines=lines[start:start+4]
        yield name,'\n'.join(l[:500]+(' …' if len(l)>500 else '') for l in lines).rstrip()

def write_failures(work):
    candidate=dict(excerpts((work/'integrated.log').read_text(),work))
    control=dict(excerpts((work/'control.log').read_text(),work))
    failures=Path(__file__).resolve().parent.parent/'failures'
    for source,target in [('integrated',candidate),('control',control)]:
        text=(work/(source+'.log')).read_text()
        for case,detail in re.findall(r'^Isolated test (.*?)\n(.*?^Aborted test .*?$)',text,re.S|re.M):
            target[case]=detail.strip()
    for filename,results in [('integrated',candidate),('control',control)]:
        blocks=[]
        for name,detail in sorted(results.items()):
            blocks.append('---- '+name+' stdout ----\n'+'\n'.join(l.rstrip() for l in detail.splitlines()))
        (failures/(filename+'.txt')).write_text('\n\n'.join(blocks).rstrip()+'\n')
