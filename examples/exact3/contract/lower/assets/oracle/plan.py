"""Select shared Plan calls using the same declaration rule as the lead."""
import re

def declarations(text):
    starts=list(re.finditer(r'^(?:@[^\n]*\n)*(?:pub )?(?:fn|const|record|sum|owner) (\w+)',text,re.M))
    parts={}
    for i,m in enumerate(starts):
        end=starts[i+1].start() if i+1<len(starts) else len(text)
        assert m[1] not in parts,m[1]
        parts[m[1]]=re.sub(r'^pub ', '', text[m.start():end], flags=re.M)
    return parts

def normalized(body):
    body=body.replace('@export_abi\n','')
    return re.sub(r'^ *//[^\n]*','',body,flags=re.M).strip()

def plan_sources(src,active,paths):
    roots=set()
    for path in paths:
        for line in (src/path).read_text().splitlines():
            if re.match(r'^from "(records|builder|rows|tables)\.lsrk" import ',line):
                roots.update(line.split(' import ')[1].split(', '))
    known=declarations(active)
    folder=src.parent/'vendor/plan/shared'
    result=[]
    for module in ('records','rows','tables','builder'):
        path=folder/(module+'.lsrk')
        result.append(declarations(path.read_text().expandtabs(2)))
    all_names=set().union(*(d.keys() for d in result))
    pending=list(roots)
    selected={}
    while pending:
        key=pending.pop()
        if key in selected: continue
        choices=[d[key] for d in result if key in d]
        assert choices,key
        if key in known: choices.append(known[key])
        if len({normalized(b) for b in choices})!=1:
            raise ValueError('Plan declaration mismatch: '+key)
        body=choices[0]
        selected[key]=body
        code=re.sub(r'"(?:[^"\\]|\\.)*"|//[^\n]*','',body)
        pending.extend(set(re.findall(r'\b\w+\b',code)) & all_names-selected.keys())
    # Follow declaration order, independent of set/hash iteration.
    order=dict.fromkeys(key for module in result for key in module)
    return '\n'.join(selected[key] for key in order if key in selected and key not in known)
