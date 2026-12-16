"""Join private records and only the referenced declarations of frozen dependencies."""
from pathlib import Path
import re
from graph import flatten

def declarations(text):
    # A blank line within an indented body is not the next declaration.
    pattern=r'^(?:pub )?(?:fn|const|record|sum) (\w+)[^\n]*(?:\n(?:[ \t]*\n)*\t[^\n]*)*'
    items={}
    for m in re.finditer(pattern,text,re.M):
        assert m[1] not in items,m[1]
        items[m[1]]=m[0]
    return items

def join():
    vendor={}
    parts=[]
    for name in Path('modules').read_text().split():
        s=Path(name+'.lsrk').read_text()
        if not name.startswith('vendor/'):
            parts.append(flatten(s))
            continue
        for key,body in declarations(s).items():
            assert key not in vendor
            vendor[key]=body.removeprefix('pub ')
    source='\n'.join(parts)
    needed=set()
    todo=set(re.findall(r'\b\w+\b',source)) & vendor.keys()
    while todo:
        key=todo.pop()
        needed.add(key)
        todo.update((set(re.findall(r'\b\w+\b',vendor[key])) & vendor.keys())-needed)
    joined='\n\n'.join([v for k,v in vendor.items() if k in needed]+[source])
    names=re.findall(r'^(?:pub )?(?:fn|record|sum|owner|const) (\w+)',joined,re.M)
    assert len(set(names))==len(names), 'duplicate joined declaration'
    return joined
