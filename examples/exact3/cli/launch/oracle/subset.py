"""Compile the actual CLI definitions reachable from launch's ABI."""
from pathlib import Path
import os,re,sys
sys.path.insert(0,'oracle')
import join

def subset(work):
    parts=[Path("launch")/s for s in Path("launch/join.list").read_text().splitlines() if s]
    join.stitch(work,[r for r in join.groups() if r['group'] in ('manual','parse','catalog','fix','process','launch')])
    src=(work/'joined.lsrk').read_text()
    active=set()
    own=[]
    for path in parts:
        text=path.read_text().rstrip()
        override=Path(os.environ.get('KMUTATE_ROOT','.')).resolve()/path
        if override.is_file():
            assert src.count(text)==1
            text=override.read_text().rstrip()
        own.append(text)
        active.update(re.findall(r'@export_abi\npub fn (\w+)',text))
    exports=sorted(active)
    src=src[:src.index(parts[0].read_text().rstrip())]+src[src.index(parts[-1].read_text().rstrip())+len(parts[-1].read_text().rstrip()):]
    own='\n'.join(own)
    matches=list(re.finditer(r'^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum|owner) (\w+)',src,re.M))
    defs={m[1]:src[m.start():matches[i+1].start() if i+1<len(matches) else len(src)] for i,m in enumerate(matches)}
    active=set(re.findall(r'\w+',own))&defs.keys()
    seen=set()
    while active:
        key=active.pop()
        seen.add(key)
        active|=(set(re.findall(r'\w+',defs[key]))&defs.keys())-seen
    body='\n'.join(s for name,s in defs.items() if name in seen)
    body+='\n'+own+'\n'
    words=set(re.findall(r'\w+',body))
    for name,symbols in re.findall(r'^from "(.*?)" import (.+)',src,re.M):
        keep=[s for s in symbols.split(', ') if s in words]
        if keep:body='from "'+name+'" import '+', '.join(keep)+'\n'+body
    return body,exports
