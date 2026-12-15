"""Select whole, unchanged declarations from the module schema provider."""
import re

def select(folder):
    files=['codegen','wire','codec','rows','unicode','debug','local','pretty','inspect']
    paths=[folder/(s+'.lsrk') for s in files]
    names=re.compile(r'^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum|owner) (\w+)',re.M)
    defs={}
    for path in paths:
        text=path.read_text()
        matches=list(names.finditer(text))
        for i,m in enumerate(matches):
            stop=matches[i+1].start() if i+1<len(matches) else len(text)
            assert m[1] not in defs
            defs[m[1]]=text[m.start():stop]
    todo={'ms_slug','ms_pascal_slug','ms_kotlin_package','ms_release_json','ms_text'}
    used=set()
    while todo:
        key=todo.pop()
        used.add(key)
        todo|=(set(re.findall(r'\w+',defs[key]))&defs.keys())-used
    return paths,'\n'.join(text for k,text in defs.items() if k in used)
