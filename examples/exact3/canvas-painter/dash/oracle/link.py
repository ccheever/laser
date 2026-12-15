"""Resolve only the artifacts Cargo built for this exact invocation."""
import json
from pathlib import Path

def libraries(run,rust,names,release=False,rung=2):
    packages=[arg for name in names for arg in ('-p',name)]
    profile=['--release'] if release else []
    log=run(rung,'cargo','build','--message-format=json','--offline','--locked',*profile,*packages,cwd=rust)
    libs={}
    for line in log.splitlines():
        if not line.startswith('{'): continue
        obj=json.loads(line)
        if obj['reason']=='compiler-artifact':
            for file in obj['filenames']:
                if file.endswith('.rlib'):
                    libs[obj['target']['name']]=Path(file).resolve()
    args=['-Ldependency='+str(d) for d in sorted({p.parent for p in libs.values()})]
    for name in names:
        lib=name.split('@')[0].replace('-','_')
        args.extend(['--extern',lib+'='+str(libs[lib])])
    return args
