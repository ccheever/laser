"""Link only declarations reachable from the motion parser, verbatim.

Other functions in property.lsrk depend on a different color snapshot.
Keep the original modules for auditing and check the joined file every run.
"""
from pathlib import Path
import re
from join import root

def closure(paths):
    names={}
    entries=[]
    for p in paths:
        source=p.read_text()
        starts=list(re.finditer(r'^(?:@\w+\n)*(?:pub )?(?:fn|record|const|enum|struct) (\w+)',source,re.M))
        for i,s in enumerate(starts):
            name=s.group(1)
            end=starts[i+1].start() if i+1<len(starts) else len(source)
            body=source[s.start():end]
            assert name not in names
            names[name]=set(re.findall(r'\b\w+\b',re.sub(r'//.*','',body)))
            entries.append((p,name,body))
    needed={'motion_transitions_parse'}
    while True:
        more=set.union(needed,*(names[n]&names.keys() for n in needed))
        if more==needed: break
        needed=more
    return {p for p,n,_ in entries if n in needed}, ''.join(b for _,n,b in entries if n in needed)

def audit():
    base=root/'vendor/motion'
    _,source=closure([base/p for p in (base/'inputs').read_text().splitlines()])
    assert (base/'linked.lsrk').read_text()==source
