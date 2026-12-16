import json
from pathlib import Path

def link(stream,names):
    libs={}
    paths=set()
    for line in stream:
        a=json.loads(line)
        if a['reason']!='compiler-artifact':continue
        for f in a['filenames']:
            if f.endswith(('.rlib','.dylib','.so')):
                libs[a['target']['name']]=f
                paths.add(str(Path(f).parent))
    args=[]
    for n in names:
        args+=['--extern',n+'='+libs[n]]
    for p in sorted(paths):
        args+=['-L','dependency='+p]
    return args
