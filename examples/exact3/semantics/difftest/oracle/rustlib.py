"""Resolve pinned dependencies by their Cargo artifact messages."""
import json
import os
from pathlib import Path

def libraries(run,src,*packages):
    args=['cargo','build','--manifest-path',src.parents[2]/'Cargo.toml','--offline','--locked',
          '--profile','host-dev','--message-format=json',
          '--target-dir',Path(os.environ['CARGO_TARGET_DIR'])/'dt/reference']
    for p in packages:
        args+=['-p',p]
    artifacts={}
    paths=set()
    for line in run(*args).splitlines():
        item=json.loads(line)
        if item['reason']!='compiler-artifact': continue
        for file in item['filenames']:
            if file.endswith(('.rlib','.dylib','.so')):
                paths.add(Path(file).parent)
                artifacts[item['target']['name']]=file
    flags=[]
    for p in packages:
        name=p.replace('-','_')
        flags+=['--extern',name+'='+artifacts[name]]
    for p in sorted(paths):
        flags+=['-L','dependency='+str(p)]
    return flags
