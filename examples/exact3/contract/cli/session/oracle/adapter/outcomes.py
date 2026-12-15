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
    for filename,results in [('integrated',candidate),('control',control)]:
        with (failures/(filename+'.txt')).open('w') as out:
            for name,detail in sorted(results.items()):
                out.write('---- '+name+' stdout ----\n'+detail+'\n\n')
