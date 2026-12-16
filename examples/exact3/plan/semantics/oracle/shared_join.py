"""Resolve public plan types and table operations in their defining modules."""
from pathlib import Path
import re,shutil

def imported(plan, work, body):
    lines=[]
    if 'fn plan_semantics_load(' in body:
        # Keep the shared Plan's private dependencies in its module.
        ops=(Path(__file__).parent/'adapter/plan_ops.lsrk').read_text()
        shutil.copyfile(plan/'shared/plan.lsrk',work/'plan.lsrk')
        lines.extend(re.findall(r'(?m)^from .*',ops))
        body+='\n'+re.sub(r'(?m)^from .*\n','',ops)
    providers={}
    for stem,kind in [('records','record'),('rows','fn'),('tables','fn')]:
        path=plan/'shared'/(stem+'.lsrk')
        shutil.copyfile(path,work/path.name)
        names=re.findall('(?m)^pub '+kind+r' (\w+)',path.read_text())
        pattern=r'(?m)^(?:pub )?'+kind+' ('+'|'.join(names)+r')\b[^\n]*\n(?:\t[^\n]*\n)*'
        body=re.sub(pattern,'',body)
        providers[path]=names
    wanted=set(re.findall(r'\b\w+\b',re.sub(r'//.*','',body)))
    records=dict(re.findall(r'(?m)^pub record (\w+):\n((?:\t[^\n]*\n)+)',(plan/'shared/records.lsrk').read_text()))
    old=set()
    while old!=wanted:
        old=wanted.copy()
        for name in old.intersection(records):
            wanted.update(re.findall(r'\bPlan\w+',records[name]))
    for path,names in providers.items():
        imported=[n for n in names if n in wanted]
        if imported:
            lines.append(f'from "{path.name}" import '+', '.join(imported))
    return '\n'.join(lines)+'\n'+body
