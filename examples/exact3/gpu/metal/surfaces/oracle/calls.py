"""Check the actual production overlay before compiling the joined crate.

A result comparison alone cannot distinguish an identical stock result.
Check each exchanged method for its expected K calls as a separate gate.
"""
from pathlib import Path
import re

def bodies(text):
    # Both sources use a closing brace at the method's own indentation.
    for m in re.finditer(r'^( *)(?:pub(?:\(super\))? )?fn (\w+)\b',text,re.M):
        close=re.search(r'^'+m[1]+r'}$',text[m.start():],re.M)
        if close:
            yield m[2], text[m.start():m.start()+close.end()]

def calls(body):
    return re.findall(r'\b(?:gm_\w+::(gm_\w+)|((?:surface::)?(?:drive|view_config)|Self::reservation))\(',body)

def entries(path):
    result={}
    for name in ('surface','window','host'):
        for method,body in bodies((path/(name+'.rs')).read_text()):
            targets=[a or b for a,b in calls(body.split("{",1)[1])]
            if targets:
                key=name+'.'+method
                assert key not in result,key
                result[key]=(targets,body)
    return result

def check(src,dst,inventory):
    actual=entries(dst)
    wanted={row.split()[0]:row.split()[1:] for row in inventory.read_text().splitlines()}
    assert {k:v[0] for k,v in actual.items()}==wanted
    refused=[]
    helpers=[]
    for key,(targets,body) in actual.items():
        name,method=key.split('.')
        stock=[b for n,b in bodies((src/(name+'.rs')).read_text()) if n==method]
        if key=="surface.read":
            stock=[b for b in stock if "layer:" in b]
        if not stock:
            helpers.append(key)
            continue
        assert len(stock)==1
        # Substitute the exact original method. A method may no longer
        # typecheck against the new struct, so run the call gate first.
        file=(dst/(name+'.rs')).read_text()
        assert file.count(body)==1
        changed=file.replace(body,stock[0])
        assert not any(n==method and [a or b for a,b in calls(b.split("{",1)[1])]==targets
                       for n,b in bodies(changed)),key
        refused.append(key)
    return dict(entries=len(actual),helpers=helpers,stock_substitutions_rejected=sorted(refused))
